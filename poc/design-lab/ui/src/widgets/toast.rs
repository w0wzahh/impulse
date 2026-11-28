//! Toasts: notes that come to a corner and go by themselves. The lifecycle (timers that wait while the pointer or the
//! focus is on the stack, the exit) and the stack's layout and motion are gpui-base's `ToastManager` and `ToastStack`;
//! the card, the host and what motion is allowed are the kit's. The host is made once where the window is composed and
//! mounted once at its root, as `Dialogs` is.

use std::{rc::Rc, time::Duration};

use gpui_kit::{
    Anchor, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, RenderOnce, SharedString, Styled,
    WeakEntity, WeakFocusHandle, Window, anchored,
    base::{Toast as Root, ToastManager, ToastMotion, ToastOptions, ToastStack, ToastStackState, ToastTransitionStatus},
    deferred, div, point,
    prelude::*,
    px,
};

use crate::{
    Role, Text,
    motion::{full, present},
    tokens,
    widgets::{
        Press, Size, Variant, button,
        button::{glyph, icon, icon_button},
        hosts, pop, text,
    },
};

/// Over the dialogs (10), under a popup (100).
const PRIORITY: usize = 12;
const WIDTH: f32 = 340.;
const MARGIN: f32 = 16.;
/// How many show at once; the older ones are hidden, and still run out their time.
const SHOWN: usize = 5;
/// A line's height over its text's size.
const LEADING: f32 = 1.4;
/// The glyph before the text and the one on the close button, and the button's side.
const GLYPH: f32 = 18.;
const CLOSE: f32 = 32.;
const TIMEOUT: Duration = Duration::from_secs(5);

type Act = Rc<dyn Fn(&mut Window, &mut App)>;

/// What to say, in at most two lines whatever it is: a title with a line under it, or a description of two lines; a glyph
/// before it, one thing to do about it. Every toast is as tall as the others.
#[derive(Clone)]
pub struct Toast {
    title: Option<SharedString>,
    description: Option<SharedString>,
    glyph: Option<&'static str>,
    role: Role,
    timeout: Option<Duration>,
    action: Option<(SharedString, Act)>,
}

/// A toast with a title; `.description(..)` adds a line under it.
pub fn toast(title: impl Into<SharedString>) -> Toast {
    Toast { title: Some(title.into()), ..note(String::new()) }
}

/// A toast of a description alone: it takes both lines, and stands in the middle of the card when it needs one.
pub fn note(description: impl Into<SharedString>) -> Toast {
    Toast { title: None, description: Some(description.into()), glyph: None, role: Role::Neutral, timeout: Some(TIMEOUT), action: None }
}

impl Toast {
    /// The line under the title: one line, cut with an ellipsis.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// An svg of the app's assets before the text, in the tone of the toast.
    pub fn icon(mut self, path: &'static str) -> Self {
        self.glyph = Some(path);
        self
    }

    /// Its tone: the edge of the card.
    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }

    /// How long it stays, while the pointer and the focus are away; five seconds by default.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// It stays until it is dismissed.
    pub fn sticky(mut self) -> Self {
        self.timeout = None;
        self
    }

    /// A button on it: `act` runs, and the toast goes.
    pub fn action(mut self, label: impl Into<SharedString>, act: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(act)));
        self
    }
}

/// A shown toast's, to take it away before its time.
#[derive(Clone)]
pub struct ToastHandle {
    host: WeakEntity<Host>,
    id: u64,
}

impl ToastHandle {
    /// Dismissing one that has gone does nothing.
    pub fn dismiss(&self, cx: &mut App) {
        if let Some(host) = self.host.upgrade() {
            host.update(cx, |host, cx| host.dismiss(self.id, cx));
        }
    }
}

/// Where the stack stands in the window: a corner, or the middle of the top or the bottom edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Spot {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    #[default]
    BottomRight,
}

impl Spot {
    fn anchor(self) -> Anchor {
        match self {
            Self::TopLeft => Anchor::TopLeft,
            Self::TopCenter => Anchor::TopCenter,
            Self::TopRight => Anchor::TopRight,
            Self::BottomLeft => Anchor::BottomLeft,
            Self::BottomCenter => Anchor::BottomCenter,
            Self::BottomRight => Anchor::BottomRight,
        }
    }

    fn at_bottom(self) -> bool {
        matches!(self, Self::BottomLeft | Self::BottomCenter | Self::BottomRight)
    }
}

/// The window's toasts.
#[derive(Clone, IntoElement)]
pub struct Toasts {
    host: Entity<Host>,
}

impl Toasts {
    pub fn new(window: &Window, cx: &mut App) -> Self {
        let host = cx.new(|cx| Host {
            manager: ToastManager::new(motion(cx)),
            snaps: !full(cx),
            back: None,
            state: ToastStackState::default(),
            focus: cx.focus_handle(),
            next: 0,
            spot: Spot::default(),
        });
        hosts::register(window.window_handle().window_id(), &host, "Toasts", cx);
        Self { host }
    }

    /// The window's, for a place that was not handed it.
    pub fn of(window: &Window, cx: &App) -> Option<Self> {
        hosts::of(window, cx).map(|host| Self { host })
    }

    /// Moves the stack, those on it too; the bottom right is where it starts.
    pub fn place(&self, spot: Spot, cx: &mut App) {
        self.host.update(cx, |host, cx| {
            host.spot = spot;
            cx.notify();
        });
    }

    /// Shows `toast` over the others, at its spot.
    pub fn push(&self, toast: Toast, cx: &mut App) -> ToastHandle {
        let id = self.host.update(cx, |host, cx| host.push(toast, cx));
        ToastHandle { host: self.host.downgrade(), id }
    }

    /// How many are mounted, those that are leaving included.
    #[cfg(test)]
    pub(super) fn mounted(&self, cx: &App) -> usize {
        self.host.read(cx).manager.len()
    }
}

impl RenderOnce for Toasts {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.host
    }
}

/// What the theme's motion allows: gpui-base's timing at full, a stack that snaps when it is not.
fn motion(cx: &App) -> ToastMotion {
    match full(cx) {
        true => ToastMotion::sonner(),
        false => ToastMotion { duration: Duration::ZERO, exit_duration: Duration::ZERO, ..ToastMotion::sonner() },
    }
}

struct Host {
    manager: ToastManager<u64, Toast>,
    /// The timing the manager was made with: it takes a new one while it holds nothing.
    snaps: bool,
    /// Where the focus was before it came into the stack: it goes back there when a press in the stack takes a toast away.
    back: Option<WeakFocusHandle>,
    state: ToastStackState,
    focus: FocusHandle,
    next: u64,
    spot: Spot,
}

impl Host {
    fn push(&mut self, toast: Toast, cx: &mut Context<Self>) -> u64 {
        let id = self.next;
        self.next += 1;
        let snaps = !full(cx);
        if self.manager.is_empty() && self.snaps != snaps {
            (self.manager, self.snaps) = (ToastManager::new(motion(cx)), snaps);
        }
        let options = ToastOptions { timeout: toast.timeout };
        self.manager.push(id, toast, options, cx.background_executor().now());
        cx.notify();
        id
    }

    fn dismiss(&mut self, id: u64, cx: &mut Context<Self>) {
        if self.manager.dismiss(&id, cx.background_executor().now()) {
            cx.notify();
        }
    }

    /// `dismiss` for a press on the toast: the focus it had leaves with it. Whether this press took it away: a second one
    /// on a toast that is leaving does not.
    fn dismiss_pressed(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let first = self.manager.dismiss(&id, cx.background_executor().now());
        if first {
            cx.notify();
        }
        if let Some(back) = self.back.as_ref().and_then(WeakFocusHandle::upgrade) {
            back.focus(window, cx);
        }
        first
    }
}

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.focus.contains_focused(window, cx) {
            self.back = window.focused(cx).map(|focus| focus.downgrade());
        }
        self.manager.advance(cx.background_executor().now(), self.state.is_expanded());
        if self.manager.is_empty() {
            // The pointer that was on the last stack is not on the next.
            self.state = ToastStackState::default();
            return div().into_any_element();
        }
        // Timers and exits run on the clock; the stack's springs ask for their own frames.
        if self.manager.iter().any(|(_, toast, status)| status != ToastTransitionStatus::Present || toast.timeout.is_some()) {
            window.request_animation_frame();
        }
        let mut stack =
            ToastStack::new("toasts", self.state.clone()).placement(self.spot.anchor()).motion(motion(cx)).focus_handle(self.focus.clone());
        for (&id, toast, status) in self.manager.visible(SHOWN) {
            let ending = status == ToastTransitionStatus::Ending;
            let shown = present((("toast", id), "shown"), !ending, window, cx).progress;
            let card = card(id, toast, status, shown, cx);
            stack = stack.item(("toast", id), card);
        }
        // A box of the window's size, the stack at its spot: nothing in it takes a press the page could have.
        let viewport = window.viewport_size();
        let corner = div().w(viewport.width).h(viewport.height).p(px(MARGIN)).flex().map(|corner| match self.spot {
            Spot::TopLeft | Spot::BottomLeft => corner.justify_start(),
            Spot::TopCenter | Spot::BottomCenter => corner.justify_center(),
            Spot::TopRight | Spot::BottomRight => corner.justify_end(),
        });
        let corner = match self.spot.at_bottom() {
            true => corner.items_end(),
            false => corner.items_start(),
        }
        .child(div().w(px(WIDTH)).child(stack));
        deferred(anchored().position(point(px(0.), px(0.))).child(corner)).with_priority(PRIORITY).into_any_element()
    }
}

fn card(id: u64, toast: &Toast, status: ToastTransitionStatus, shown: f32, cx: &mut Context<Host>) -> impl IntoElement + use<> {
    let t = tokens(cx);
    let c = t.color;
    let tone = if toast.role == Role::Neutral { c.stroke_3 } else { c.tone(toast.role).base };
    let (name, hint) = (t.character.of_text(Text::Name).size, t.character.of_text(Text::Hint).size);
    let line = t.text(name.max(hint)) * LEADING;
    let titled = toast.title.is_some();
    let words = div()
        .flex_1()
        .min_w_0()
        .h(line * 2.)
        .overflow_hidden()
        .flex()
        .flex_col()
        .justify_center()
        .children(toast.title.clone().map(|title| text(Text::Name, title, cx).h(line).line_height(line).truncate().text_color(c.text_1)))
        .children(toast.description.clone().map(|description| {
            let lines = text(Text::Hint, description, cx).line_height(line).text_color(if titled { c.text_2 } else { c.text_1 });
            if titled { lines.h(line).truncate() } else { lines.max_h(line * 2.).line_clamp(2).text_ellipsis() }
        }));
    let before = toast.glyph.map(|path| icon(path, GLYPH, if toast.role == Role::Neutral { c.text_2 } else { c.tone(toast.role).ink }));
    let act = toast.action.clone().map(|(label, act)| {
        button(("toast-act", id), label, Variant::Ghost, Role::Neutral, Size::Sm, cx).on_press(cx.listener(move |host, _, window, cx| {
            // After the toast has gone and the focus is back: an action may push a toast or open a dialog.
            if host.dismiss_pressed(id, window, cx) {
                let act = act.clone();
                window.defer(cx, move |window, cx| act(window, cx));
            }
        }))
    });
    let close = icon_button(("toast-close", id), "Dismiss", icon(glyph::X, GLYPH, c.text_3), CLOSE, cx).on_press(cx.listener(
        move |host, _, window, cx| {
            host.dismiss_pressed(id, window, cx);
        },
    ));
    let body = pop(cx)
        .border_l_2()
        .border_color(tone)
        .h(line * 2. + t.u(3.) * 2.)
        .pl(t.u(3.))
        .pr(t.u(2.))
        .flex()
        .items_center()
        .gap(t.u(2.5))
        .opacity(shown)
        .children(before)
        .child(words)
        .children(act)
        .child(close);
    Root::new(("toast-root", id)).transition_status(status).child(body)
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc, time::Duration};

    use gpui_kit::{AnyWindowHandle, Context, FocusHandle, IntoElement, Render, TestAppContext, Window, div, prelude::*};
    use tweak_theme::{Knobs, Motion};

    use super::{Spot, Toasts, note, toast};
    use crate::{
        testing::{app, draw, hover, press, set_knobs},
        widgets::navigable,
    };

    struct Page(Toasts, FocusHandle);

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            navigable(div().size_full()).track_focus(&self.1).child(self.0.clone())
        }
    }

    struct Run {
        cx: TestAppContext,
        window: AnyWindowHandle,
        toasts: Toasts,
    }

    impl Run {
        fn new(motion: Motion) -> Self {
            let mut cx = app();
            cx.update(|cx| set_knobs(cx, Knobs { motion, ..Knobs::default() }));
            let window: AnyWindowHandle = cx
                .add_window(|window, cx| {
                    let root = cx.focus_handle();
                    root.focus(window, cx);
                    Page(Toasts::new(window, cx), root)
                })
                .into();
            let toasts = cx.update_window(window, |_, window, cx| Toasts::of(window, cx).unwrap()).unwrap();
            draw(&mut cx, window);
            Self { cx, window, toasts }
        }

        /// The clock `millis` on, then a frame.
        fn wait(&mut self, millis: u64) {
            self.cx.executor().advance_clock(Duration::from_millis(millis));
            draw(&mut self.cx, self.window);
        }

        fn mounted(&mut self) -> usize {
            self.cx.update(|cx| self.toasts.mounted(cx))
        }
    }

    #[test]
    fn a_toast_goes_by_itself_once_its_time_is_up_and_a_sticky_one_stays() {
        let mut run = Run::new(Motion::Full);
        run.cx.update(|cx| {
            run.toasts.push(toast("Saved").timeout(Duration::from_secs(1)), cx);
            run.toasts.push(toast("Stays").sticky(), cx);
        });
        run.wait(0);
        assert_eq!(run.mounted(), 2);
        run.wait(400);
        run.wait(900);
        assert_eq!(run.mounted(), 2, "its second has not run out");
        run.wait(200);
        assert_eq!(run.mounted(), 2, "it is leaving, and drawn until its exit ends");
        run.wait(300);
        assert_eq!(run.mounted(), 1, "the sticky one is left");
        run.wait(60_000);
        assert_eq!(run.mounted(), 1);
    }

    #[test]
    fn with_no_motion_a_toast_goes_the_moment_its_time_is_up() {
        let mut run = Run::new(Motion::None);
        run.cx.update(|cx| run.toasts.push(toast("Saved").timeout(Duration::from_secs(1)), cx));
        run.wait(0);
        run.wait(900);
        assert_eq!(run.mounted(), 1);
        run.wait(200);
        assert_eq!(run.mounted(), 0);
    }

    #[test]
    fn a_toast_follows_the_motion_level_set_after_its_window_was_made() {
        let mut run = Run::new(Motion::Full);
        run.cx.update(|cx| set_knobs(cx, Knobs { motion: Motion::None, ..Knobs::default() }));
        run.cx.update(|cx| run.toasts.push(toast("Saved").timeout(Duration::from_secs(1)), cx));
        run.wait(0);
        run.wait(1_100);
        assert_eq!(run.mounted(), 0);
    }

    #[test]
    fn a_toast_waits_while_the_pointer_is_on_the_stack() {
        let mut run = Run::new(Motion::Full);
        run.cx.update(|cx| run.toasts.push(toast("Saved").timeout(Duration::from_secs(1)), cx));
        run.wait(0);
        run.wait(400);
        let (width, height) = run
            .cx
            .update_window(run.window, |_, window, _| {
                let size = window.viewport_size();
                (f32::from(size.width), f32::from(size.height))
            })
            .unwrap();
        let on_it = (width - super::MARGIN - 20., height - super::MARGIN - 10.);
        hover(&mut run.cx, run.window, on_it.0, on_it.1);
        run.wait(5_000);
        run.wait(300);
        assert_eq!(run.mounted(), 1, "its time does not run while the pointer is on it");
        hover(&mut run.cx, run.window, 10., 10.);
        run.wait(1_100);
        run.wait(300);
        assert_eq!(run.mounted(), 0, "it goes once the pointer has left");
    }

    #[test]
    fn a_toasts_action_runs_and_takes_it_away_and_so_does_its_close_button() {
        let mut run = Run::new(Motion::None);
        let acted = Rc::new(Cell::new(0));
        let counted = acted.clone();
        run.cx.update(|cx| run.toasts.push(toast("Deleted").sticky().action("Undo", move |_, _| counted.set(counted.get() + 1)), cx));
        run.wait(0);
        press(&mut run.cx, run.window, "tab enter");
        assert_eq!((acted.get(), run.mounted()), (1, 0), "the first stop is the action");
        run.cx.update(|cx| run.toasts.push(toast("Closed").sticky(), cx));
        run.wait(0);
        assert_eq!(run.mounted(), 1);
        press(&mut run.cx, run.window, "tab enter");
        assert_eq!((acted.get(), run.mounted()), (1, 0), "with no action the first stop is the close button");
    }

    #[test]
    fn a_handle_dismisses_its_toast_and_nothing_else() {
        let mut run = Run::new(Motion::None);
        let handle = run.cx.update(|cx| {
            let first = run.toasts.push(toast("One").sticky(), cx);
            run.toasts.push(toast("Two").sticky(), cx);
            first
        });
        run.wait(0);
        run.cx.update(|cx| {
            handle.dismiss(cx);
            handle.dismiss(cx);
        });
        run.wait(0);
        assert_eq!(run.mounted(), 1);
    }

    #[test]
    fn an_action_may_push_a_toast_of_its_own_and_a_stack_that_emptied_forgets_the_pointer() {
        let mut run = Run::new(Motion::Full);
        run.cx.update(|cx| {
            run.toasts.push(
                toast("Deleted").sticky().action("Undo", |window, cx| {
                    let toasts = Toasts::of(window, cx).expect("the window's toasts");
                    toasts.push(toast("Restored").sticky(), cx);
                }),
                cx,
            );
        });
        run.wait(0);
        press(&mut run.cx, run.window, "tab enter");
        run.wait(400);
        assert_eq!(run.mounted(), 1, "the toast it pushed is shown and the first has gone");
        let (width, height) = run
            .cx
            .update_window(run.window, |_, window, _| {
                let size = window.viewport_size();
                (f32::from(size.width), f32::from(size.height))
            })
            .unwrap();
        hover(&mut run.cx, run.window, width - super::MARGIN - 20., height - super::MARGIN - 10.);
        run.cx.update(|cx| run.toasts.push(toast("Timed").timeout(Duration::from_secs(1)), cx));
        run.wait(0);
        run.wait(400);
        run.wait(5_000);
        assert_eq!(run.mounted(), 2, "held while the pointer is on the stack");
        let hovered = run.toasts.clone();
        run.cx.update(|cx| hovered.host.update(cx, |host, cx| drop(host.manager.dismiss_all(cx.background_executor().now()))));
        run.wait(0);
        run.wait(400);
        assert_eq!(run.mounted(), 0);
        run.cx.update(|cx| run.toasts.push(toast("Again").timeout(Duration::from_secs(1)), cx));
        run.wait(0);
        run.wait(400);
        run.wait(1_100);
        run.wait(300);
        assert_eq!(run.mounted(), 0, "a new stack does not wait for a pointer that left with the old one");
    }

    /// Whether a timed toast stood at `spot` is still there well past its time, held because the pointer was put where
    /// a toast at `probe` would be.
    fn held_at(spot: Spot, probe: Spot) -> bool {
        let mut run = Run::new(Motion::None);
        let (toasts, window) = (run.toasts.clone(), run.window);
        run.cx.update(|cx| {
            toasts.place(spot, cx);
            toasts.push(toast("Held").timeout(Duration::from_secs(1)), cx);
        });
        run.wait(0);
        let size = run.cx.update_window(window, |_, window, _| window.viewport_size()).unwrap();
        let (w, h, edge) = (f32::from(size.width), f32::from(size.height), super::MARGIN + 20.);
        let x = match probe {
            Spot::TopLeft | Spot::BottomLeft => edge,
            Spot::TopCenter | Spot::BottomCenter => w / 2.,
            Spot::TopRight | Spot::BottomRight => w - edge,
        };
        let y = if probe.at_bottom() { h - edge } else { edge };
        hover(&mut run.cx, window, x, y);
        run.wait(3_000);
        run.mounted() == 1
    }

    #[test]
    fn the_stack_stands_where_it_is_placed() {
        use Spot::*;
        for spot in [TopLeft, TopCenter, TopRight, BottomLeft, BottomCenter, BottomRight] {
            assert!(held_at(spot, spot), "{spot:?} holds a pointer put there");
        }
        assert!(!held_at(BottomRight, TopLeft), "and the bottom right, where it starts, does not hold one at the top left");
        assert!(!held_at(TopCenter, BottomRight));
        assert!(!held_at(BottomLeft, BottomRight));
    }

    /// How tall `shown` stands at the bottom right of an 800 px window: the nearest the pointer can be to the top of the
    /// stack and still hold it, found by walking up from the margin.
    fn height_of(shown: super::Toast) -> u32 {
        let mut height = 0;
        for up in (0..160).step_by(2) {
            let mut run = Run::new(Motion::None);
            let (toasts, window) = (run.toasts.clone(), run.window);
            run.cx.update(|cx| toasts.push(shown.clone().timeout(Duration::from_secs(1)), cx));
            run.wait(0);
            let size = run.cx.update_window(window, |_, window, _| window.viewport_size()).unwrap();
            let x = f32::from(size.width) - super::MARGIN - 10.;
            hover(&mut run.cx, window, x, f32::from(size.height) - super::MARGIN - up as f32);
            run.wait(3_000);
            if run.mounted() == 1 {
                height = up;
            }
        }
        height
    }

    #[test]
    fn every_toast_is_as_tall_as_the_others_whatever_it_says() {
        let long = "A description that goes on and on until it has to be cut off, and it will not take a third line of the card.";
        let heights = [
            height_of(toast("Saved")),
            height_of(toast("Saved").description("The preset is on disk.")),
            height_of(note("One line")),
            height_of(note(long)),
            height_of(toast(long).description(long).icon("icons/check.svg").action("Undo", |_, _| {})),
        ];
        assert!(heights[0] > 40, "a card has its height: {heights:?}");
        assert!(heights.iter().all(|&height| height == heights[0]), "{heights:?}");
    }
}
