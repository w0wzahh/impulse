//! The stack of dialogs: commands in, gpui-base's dialog for the top one, inert cards for the rest. Nothing here lays out
//! by the stack's depth: a card is its own size, and the depth moves what is painted (a lift, an opacity).

use std::{collections::HashMap, rc::Rc};

use gpui_kit::{
    AnyElement, App, AppContext, ClickEvent, Context, Entity, EntityId, FocusHandle, Global, InteractiveElement, IntoElement,
    ParentElement, Render, RenderOnce, SharedString, Size, Styled, WeakEntity, Window, WindowId, anchored,
    base::{AlertDialog, Dialog as Base},
    deferred, div, hsla, point,
    prelude::*,
    px,
};

use crate::{
    Motion,
    motion::{fade_to, present, slide_to},
    tokens,
    widgets::Dismiss,
};

/// How far a card above lifts the one under it, and how far a card rises as it enters.
const LIFT: f32 = 12.;
const RISE: f32 = 8.;
/// What a card keeps of its opacity for each one above it; past `BEHIND` it is not painted.
const COVERED: f32 = 0.6;
const BEHIND: f32 = 2.;
/// Under the cards, in `deferred`'s order: over the page, under gpui-base's dialog (10).
const SCRIM: usize = 8;
const INERT: usize = 9;

type Build = Rc<dyn Fn(&DialogHandle, &mut Window, &mut App) -> AnyElement>;
type Closed = Rc<dyn Fn(&mut Window, &mut App)>;

/// What to open: a name for assistive tech, and the card, built each frame it is shown.
#[derive(Clone)]
pub struct Dialog {
    name: SharedString,
    alert: bool,
    build: Build,
    closed: Option<Closed>,
}

pub fn dialog(name: impl Into<SharedString>, build: impl Fn(&DialogHandle, &mut Window, &mut App) -> AnyElement + 'static) -> Dialog {
    Dialog { name: name.into(), alert: false, build: Rc::new(build), closed: None }
}

impl Dialog {
    /// An alert dialog: its role says so, and a press on the scrim does not close it.
    pub fn alert(mut self) -> Self {
        self.alert = true;
        self
    }

    /// Called once it has been closed, by whatever means.
    pub fn on_close(mut self, closed: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.closed = Some(Rc::new(closed));
        self
    }
}

/// An open dialog's, to close it from its card.
#[derive(Clone)]
pub struct DialogHandle {
    host: WeakEntity<Host>,
    id: u64,
}

impl DialogHandle {
    /// Closing a closed dialog does nothing.
    pub fn close(&self, window: &mut Window, cx: &mut App) {
        if let Some(host) = self.host.upgrade() {
            host.update(cx, |host, cx| host.close(self.id, window, cx));
        }
    }
}

struct Entry {
    id: u64,
    dialog: Dialog,
    /// Until its exit ends it stays, closed.
    open: bool,
    /// Where the focus was when it opened, to go back to.
    opener: Option<FocusHandle>,
    /// The card's: the focus goes in on open, so Escape and Tab reach it.
    focus: FocusHandle,
}

/// The window's dialogs, made once where the window is composed and mounted once at its root, over the page.
#[derive(Clone, IntoElement)]
pub struct Dialogs {
    host: Entity<Host>,
}

#[derive(Default)]
struct Hosts(HashMap<WindowId, (EntityId, WeakEntity<Host>)>);

impl Global for Hosts {}

impl Dialogs {
    pub fn new(window: &Window, cx: &mut App) -> Self {
        let (window_id, host) = (window.window_handle().window_id(), cx.new(|_| Host { stack: Vec::new(), next: 0 }));
        let hosts = &mut cx.default_global::<Hosts>().0;
        debug_assert!(hosts.get(&window_id).is_none_or(|(_, live)| live.upgrade().is_none()), "a window has one Dialogs");
        hosts.insert(window_id, (host.entity_id(), host.downgrade()));
        let id = host.entity_id();
        // Only the host that is the window's takes its entry away.
        cx.observe_release(&host, move |_, cx| {
            let hosts = &mut cx.default_global::<Hosts>().0;
            if hosts.get(&window_id).is_some_and(|(is, _)| *is == id) {
                hosts.remove(&window_id);
            }
        })
        .detach();
        Self { host }
    }

    /// The window's, for a place that was not handed it.
    pub fn of(window: &Window, cx: &App) -> Option<Self> {
        let (_, host) = cx.try_global::<Hosts>()?.0.get(&window.window_handle().window_id())?;
        host.upgrade().map(|host| Self { host })
    }

    /// Opens `dialog` over the others: the focus goes into it, and comes back to where it was when it closes.
    pub fn open(&self, dialog: Dialog, window: &mut Window, cx: &mut App) -> DialogHandle {
        let id = self.host.update(cx, |host, cx| host.open(dialog, window, cx));
        DialogHandle { host: self.host.downgrade(), id }
    }

    /// How many are open, not counting those that are closing.
    #[cfg(test)]
    pub(super) fn open_count(&self, cx: &App) -> usize {
        self.host.read(cx).stack.iter().filter(|entry| entry.open).count()
    }

    /// How many are drawn, closing ones included.
    #[cfg(test)]
    pub(super) fn drawn_count(&self, cx: &App) -> usize {
        self.host.read(cx).stack.len()
    }
}

impl RenderOnce for Dialogs {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.host
    }
}

struct Host {
    /// In the order they opened.
    stack: Vec<Entry>,
    next: u64,
}

impl Host {
    /// The last open one: the one that has the input.
    fn top(&self) -> Option<usize> {
        self.stack.iter().rposition(|entry| entry.open)
    }

    fn open(&mut self, dialog: Dialog, window: &mut Window, cx: &mut Context<Self>) -> u64 {
        let (id, focus) = (self.next, cx.focus_handle());
        self.next += 1;
        self.stack.push(Entry { id, dialog, open: true, opener: window.focused(cx), focus: focus.clone() });
        focus.focus(window, cx);
        cx.notify();
        id
    }

    fn close(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let was_top = self.top().is_some_and(|at| self.stack[at].id == id);
        let Some(entry) = self.stack.iter_mut().find(|entry| entry.id == id && entry.open) else { return };
        entry.open = false;
        let (opener, closed) = (entry.opener.take(), entry.dialog.closed.clone());
        if was_top && let Some(back) = opener.or_else(|| self.top().map(|at| self.stack[at].focus.clone())) {
            back.focus(window, cx);
        }
        cx.notify();
        if let Some(closed) = closed {
            window.defer(cx, move |window, cx| closed(window, cx));
        }
    }
}

/// `child` over the whole window, centered, at `priority`: it paints after the page, and after the layers under it.
fn layer(priority: usize, window: Size<gpui_kit::Pixels>, padding: gpui_kit::Pixels, child: impl IntoElement) -> AnyElement {
    let host = div().w(window.width).h(window.height).p(padding).flex().items_center().justify_center().child(child);
    deferred(anchored().position(point(px(0.), px(0.))).child(host)).with_priority(priority).into_any_element()
}

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let (level, dark, padding) = (t.motion, t.dark, t.u(6.));
        let viewport = window.viewport_size();
        let host = cx.entity();
        let top = self.top();
        let mut layers = Vec::new();

        let scrim = present("dialogs-scrim", top.is_some(), window, cx);
        if scrim.should_render() {
            let color = hsla(0., 0., 0., if dark { 0.55 } else { 0.35 });
            // It blocks the pointer from the page while a dialog is open; the top dialog's backdrop, over it, takes the press.
            let scrim = div().size_full().bg(color).opacity(scrim.progress).when(top.is_some(), |scrim| scrim.occlude());
            layers.push(layer(SCRIM, viewport, px(0.), scrim));
        }

        let mut above = vec![0usize; self.stack.len()];
        let mut opens = 0;
        for (at, entry) in self.stack.iter().enumerate().rev() {
            above[at] = opens;
            opens += usize::from(entry.open);
        }

        let mut gone = Vec::new();
        for (at, entry) in self.stack.iter().enumerate() {
            let key = entry.id as usize;
            let shown = present((key, "present"), entry.open, window, cx);
            if !shown.should_render() {
                gone.push(entry.id);
                continue;
            }
            // What is over a card moves it back: a depth that is retargeted as dialogs open and close over it.
            let covered = above[at] as f32;
            let (depth, veil) = (slide_to((key, "depth"), covered, window, cx), fade_to((key, "veil"), covered, window, cx));
            let (lift, rise, alpha) = match level {
                Motion::Full => {
                    (depth.min(BEHIND + 1.) * LIFT, (1. - shown.progress) * RISE, COVERED.powf(veil) * (BEHIND + 1. - veil).clamp(0., 1.))
                }
                _ => (0., 0., (1. - veil).clamp(0., 1.)),
            };
            let alpha = alpha * shown.progress;
            if alpha <= 0. && top != Some(at) {
                continue;
            }

            let handle = DialogHandle { host: host.downgrade(), id: entry.id };
            let card = (entry.dialog.build)(&handle, window, cx);
            let escape = handle.clone();
            let card = div()
                .id(("dialog", key))
                .track_focus(&entry.focus)
                .on_action(move |_: &Dismiss, window, cx| escape.close(window, cx))
                // A press in the card is not one on the backdrop under it, as gpui-base's own popup keeps it.
                .occlude()
                .relative()
                .top(px(rise - lift))
                .opacity(alpha)
                .flex()
                .flex_col()
                .max_w_full()
                .child(card);

            if top != Some(at) {
                layers.push(layer(INERT, viewport, padding, card));
                continue;
            }
            let closed = move |_: &ClickEvent, window: &mut Window, cx: &mut App| handle.close(window, cx);
            // The scrim is the host's; this backdrop only takes the press, for the top dialog to close on.
            let catcher = div().size_full();
            layers.push(if entry.dialog.alert {
                AlertDialog::new(cx).close_on_escape(false).backdrop(catcher).popup(card).on_close(closed).p(padding).into_any_element()
            } else {
                Base::new(cx)
                    .accessibility_label(entry.dialog.name.clone())
                    .close_on_escape(false)
                    .backdrop(catcher)
                    .popup(card)
                    .on_close(closed)
                    .p(padding)
                    .into_any_element()
            });
        }
        if !gone.is_empty() {
            // Not in a draw: a notify there would not repaint.
            window.defer(cx, move |_, cx| {
                host.update(cx, |host, cx| {
                    host.stack.retain(|entry| !gone.contains(&entry.id));
                    cx.notify();
                })
            });
        }
        div().children(layers)
    }
}
