//! A popover in a headless window: it opens beside its trigger, goes to the other side at the window's edge, follows its
//! trigger, closes on Escape or a press outside and gives the focus back, and is drawn until its exit ends.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use gpui_kit::{
    AnyWindowHandle, Bounds, Context, FocusHandle, IntoElement, Pixels, Render, TestAppContext, Window, base::ElementExt, div, prelude::*,
    px,
};
use tweak_theme::{Knobs, Motion};

use super::popover;
use crate::{
    Role,
    testing::{app, click, draw, press, set_knobs},
    widgets::{Dropdown, MenuEvent, Press, Size, Variant, button, navigable},
};

/// Where the trigger and the content were drawn: `debug_selector` records nothing in a release build. The content's is
/// cleared with each render, so a popover that is not drawn leaves none.
#[derive(Clone, Default)]
struct Drawn {
    trigger: Rc<Cell<Bounds<Pixels>>>,
    content: Rc<Cell<Option<Bounds<Pixels>>>>,
}

/// What owns the popover's open state: whether it is open, whether it does as it is asked, and what it was asked.
#[derive(Clone)]
struct Owner {
    open: Rc<Cell<bool>>,
    follows: Rc<Cell<bool>>,
    asked: Rc<RefCell<Vec<bool>>>,
}

/// The popover's trigger at `at`, and a content of a dropdown and a button that closes it.
struct Page {
    root: FocusHandle,
    at: Rc<Cell<(f32, f32)>>,
    drawn: Drawn,
    /// Whether the dropdown's list is open.
    list: Rc<Cell<bool>>,
    owner: Option<Owner>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (x, y) = self.at.get();
        let (list, page) = (self.list.clone(), cx.weak_entity());
        let owner_page = page.clone();
        let Drawn { trigger, content } = self.drawn.clone();
        content.set(None);
        let at = button("open", "Open", Variant::Outline, Role::Neutral, Size::Md, cx).on_prepaint(move |bounds, _, _| trigger.set(bounds));
        let filters = popover("Filters", at, move |handle, _, cx| {
            let handle = handle.clone();
            let close = button("apply", "Apply", Variant::Solid, Role::Accent, Size::Md, cx)
                .on_press(move |_, window, cx| handle.close(window, cx));
            let open = list.get();
            let pick = Dropdown::new(
                |label| div().id("pick").h(px(30.)).child(label),
                "Pick",
                ["A", "B"],
                0,
                move |event, _, cx| {
                    list.set(matches!(event, MenuEvent::Open(true)));
                    page.update(cx, |_, cx| cx.notify()).ok();
                },
            )
            .open(open);
            div().w_full().child(pick).child(close).on_prepaint(move |bounds, _, _| content.set(Some(bounds)))
        });
        let filters = match self.owner.clone() {
            Some(owner) => filters.open(owner.open.get()).on_open_change(move |open, _, cx| {
                owner.asked.borrow_mut().push(open);
                if owner.follows.get() {
                    owner.open.set(open);
                }
                owner_page.update(cx, |_, cx| cx.notify()).ok();
            }),
            None => filters,
        };
        navigable(div().size_full()).track_focus(&self.root).child(div().absolute().left(px(x)).top(px(y)).child(filters))
    }
}

struct Run {
    cx: TestAppContext,
    window: AnyWindowHandle,
    at: Rc<Cell<(f32, f32)>>,
    drawn: Drawn,
    owner: Option<Owner>,
}

impl Run {
    fn new(motion: Motion, at: (f32, f32)) -> Self {
        Self::with(motion, at, None)
    }

    fn owned(motion: Motion, at: (f32, f32)) -> Self {
        let owner = Owner { open: Rc::default(), follows: Rc::new(Cell::new(true)), asked: Rc::default() };
        Self::with(motion, at, Some(owner))
    }

    fn with(motion: Motion, at: (f32, f32), owner: Option<Owner>) -> Self {
        let mut cx = app();
        cx.update(|cx| set_knobs(cx, Knobs { motion, ..Knobs::default() }));
        let (at, drawn) = (Rc::new(Cell::new(at)), Drawn::default());
        let window: AnyWindowHandle = cx
            .add_window({
                let (at, drawn, owner) = (at.clone(), drawn.clone(), owner.clone());
                move |window, cx| {
                    let root = cx.focus_handle();
                    root.focus(window, cx);
                    Page { root, at, drawn, list: Rc::default(), owner }
                }
            })
            .into();
        // The first frame notes where the trigger is, the next places a popover by it.
        draw(&mut cx, window);
        draw(&mut cx, window);
        Self { cx, window, at, drawn, owner }
    }

    /// Draws again what its owner has changed.
    fn refresh(&mut self) {
        self.cx.update_window(self.window, |_, window, _| window.refresh()).unwrap();
        draw(&mut self.cx, self.window);
    }

    fn press(&mut self, keys: &'static str) {
        press(&mut self.cx, self.window, keys);
    }

    fn click(&mut self, x: f32, y: f32) {
        click(&mut self.cx, self.window, x, y);
    }

    fn wait(&mut self, millis: u64) {
        self.cx.executor().advance_clock(Duration::from_millis(millis));
        draw(&mut self.cx, self.window);
    }

    /// Where the popover was drawn, if it was.
    fn drawn(&self) -> Option<Bounds<Pixels>> {
        self.drawn.content.get()
    }

    fn content(&self) -> Bounds<Pixels> {
        self.drawn().expect("the popover is drawn")
    }

    fn trigger(&self) -> Bounds<Pixels> {
        self.drawn.trigger.get()
    }

    fn height(&mut self) -> f32 {
        self.cx.update_window(self.window, |_, window, _| f32::from(window.viewport_size().height)).unwrap()
    }

    /// Tab to the trigger, Enter on it.
    fn open(&mut self) {
        self.press("tab enter");
    }
}

#[test]
fn a_press_opens_it_under_its_trigger_and_the_trigger_closes_it() {
    // Far enough from the window's edge for it to stand centered.
    let mut run = Run::new(Motion::None, (400., 100.));
    assert!(run.drawn().is_none());
    run.open();
    let (trigger, content) = (run.trigger(), run.content());
    assert!(content.top() >= trigger.bottom(), "{content:?} under {trigger:?}");
    assert!((content.center().x - trigger.center().x).abs() <= px(1.), "centered on it");
    // The focus is in the popover: a press on the trigger, which is not outside it, closes it.
    let at = run.trigger().center();
    run.click(f32::from(at.x), f32::from(at.y));
    assert!(run.drawn().is_none(), "the trigger closes it");
}

#[test]
fn the_focus_goes_in_on_open_and_back_on_close_by_escape_or_by_its_own_button() {
    let mut run = Run::new(Motion::None, (100., 100.));
    run.open();
    run.press("tab tab enter");
    assert!(run.drawn().is_none(), "Tab reached the dropdown, then the button inside; Enter on it closed the popover");
    run.press("enter");
    assert!(run.drawn().is_some(), "the focus is back on the trigger");
    run.press("escape");
    assert!(run.drawn().is_none(), "Escape closes it");
    run.press("enter");
    assert!(run.drawn().is_some(), "and the focus is on the trigger again");
}

#[test]
fn a_press_outside_closes_it_and_one_inside_does_not() {
    let mut run = Run::new(Motion::None, (100., 100.));
    run.open();
    let content = run.content();
    // On the pop's padding, off the button.
    run.click(f32::from(content.left()) - 4., f32::from(content.bottom()) + 4.);
    assert!(run.drawn().is_some(), "inside the pop is not outside it");
    run.click(600., 500.);
    assert!(run.drawn().is_none(), "outside it closes it");
}

#[test]
fn it_goes_over_its_trigger_near_the_bottom_and_follows_it_when_it_moves() {
    let mut run = Run::new(Motion::None, (100., 0.));
    let bottom = run.height() - 60.;
    run.at.set((100., bottom));
    run.cx.update_window(run.window, |_, window, _| window.refresh()).unwrap();
    draw(&mut run.cx, run.window);
    run.open();
    let (trigger, content) = (run.trigger(), run.content());
    assert!(content.bottom() <= trigger.top(), "flipped above: {content:?} over {trigger:?}");
    run.at.set((100., 100.));
    run.cx.update_window(run.window, |_, window, _| window.refresh()).unwrap();
    draw(&mut run.cx, run.window);
    draw(&mut run.cx, run.window);
    let (trigger, content) = (run.trigger(), run.content());
    assert!(content.top() >= trigger.bottom(), "back below it, a frame after: {content:?} under {trigger:?}");
}

#[test]
fn a_closing_popover_is_drawn_until_its_exit_ends_and_none_snaps_it() {
    let mut run = Run::new(Motion::Full, (100., 100.));
    run.open();
    run.wait(1000);
    run.press("escape");
    assert!(run.drawn().is_some(), "closed, still drawn");
    run.wait(1000);
    run.wait(0);
    assert!(run.drawn().is_none(), "gone once its exit ended");
    let mut snap = Run::new(Motion::None, (100., 100.));
    snap.open();
    snap.press("escape");
    assert!(snap.drawn().is_none(), "and at once with motion none");
}

#[test]
fn escape_closes_a_list_open_in_it_before_it_closes_itself() {
    let mut run = Run::new(Motion::None, (400., 100.));
    run.open();
    run.press("tab down");
    run.press("escape");
    assert!(run.drawn().is_some(), "the list closed, the popover did not");
    run.press("escape");
    assert!(run.drawn().is_none(), "the next Escape is the popover's");
}

#[test]
fn an_owner_opens_it_from_anywhere_and_hears_what_the_user_asks() {
    let mut run = Run::owned(Motion::None, (400., 100.));
    let owner = run.owner.clone().unwrap();
    assert!(run.drawn().is_none());
    owner.open.set(true);
    run.refresh();
    assert!(run.drawn().is_some(), "the owner opened it");
    run.press("escape");
    assert_eq!(*owner.asked.borrow(), [false], "Escape asks for it to be closed");
    assert!(run.drawn().is_none(), "and the owner, who follows, closes it");
    owner.open.set(true);
    run.refresh();
    owner.follows.set(false);
    run.press("escape");
    assert_eq!(owner.asked.borrow().len(), 2);
    assert!(run.drawn().is_some(), "an owner that does not follow keeps it open");
}
