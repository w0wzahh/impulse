//! The tabs' keys in a headless window.

use std::{cell::Cell, rc::Rc};

use gpui_kit::{Bounds, Context, FocusHandle, IntoElement, Pixels, Render, Window, base::ElementExt, div, prelude::*, px};

use super::tabs;
use crate::{
    testing::{app, press, window_of},
    widgets::navigable,
};

/// Three tabs in an app that keeps the pick.
struct Strip {
    root: FocusHandle,
    picked: Rc<Cell<usize>>,
}

impl Render for Strip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (picked, this) = (self.picked.clone(), cx.weak_entity());
        let strip = tabs("tabs", "Pages", ["A", "B", "C"], self.picked.get(), move |at, _, cx| {
            picked.set(at);
            this.update(cx, |_, cx| cx.notify()).ok();
        });
        navigable(div().size_full()).track_focus(&self.root).child(strip)
    }
}

#[test]
fn the_tabs_are_one_stop_and_the_arrows_pick_and_move_the_focus() {
    let mut cx = app();
    let picked = Rc::new(Cell::new(0));
    let window = window_of(&mut cx, {
        let picked = picked.clone();
        move |root| Strip { root, picked }
    });
    press(&mut cx, window, "tab right");
    assert_eq!(picked.get(), 1);
    press(&mut cx, window, "end");
    assert_eq!(picked.get(), 2);
    press(&mut cx, window, "right");
    assert_eq!(picked.get(), 2, "the last tab has no next");
    press(&mut cx, window, "left");
    assert_eq!(picked.get(), 1, "the focus was on the last tab");
}

/// A rail 200 px wide of three tabs, a badge on the first two, whose bounds it notes.
struct Rail {
    root: FocusHandle,
    picked: Rc<Cell<usize>>,
    badges: [Rc<Cell<Bounds<Pixels>>>; 2],
}

impl Render for Rail {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (picked, this) = (self.picked.clone(), cx.weak_entity());
        let badge = |at: usize| {
            let seen = self.badges[at].clone();
            div().id(("badge", at)).size(px(10.)).on_prepaint(move |bounds, _, _| seen.set(bounds))
        };
        let rail = tabs("rail", "Settings", ["A", "Bravo", "C"], self.picked.get(), move |at, _, cx| {
            picked.set(at);
            this.update(cx, |_, cx| cx.notify()).ok();
        })
        .vertical()
        .w(px(200.))
        .badge(0, "2 new", badge(0))
        .badge(1, "1 new", badge(1));
        navigable(div().size_full()).track_focus(&self.root).child(rail)
    }
}

#[test]
fn a_rail_stacks_its_tabs_takes_up_and_down_and_ends_each_tab_with_its_badge() {
    let mut cx = app();
    let (picked, badges) = (Rc::new(Cell::new(0)), [Rc::new(Cell::new(Bounds::default())), Rc::new(Cell::new(Bounds::default()))]);
    let window = window_of(&mut cx, {
        let (picked, badges) = (picked.clone(), badges.clone());
        move |root| Rail { root, picked, badges }
    });
    press(&mut cx, window, "tab down");
    assert_eq!(picked.get(), 1);
    press(&mut cx, window, "end");
    assert_eq!(picked.get(), 2);
    press(&mut cx, window, "up");
    assert_eq!(picked.get(), 1);
    let (first, second) = (badges[0].get(), badges[1].get());
    assert!(second.top() >= first.bottom(), "one under the other: {first:?}, {second:?}");
    assert_eq!(first.right(), second.right(), "at the rail's end, whatever the label's width");
    assert!(first.right() > px(150.) && first.right() <= px(200.), "{first:?}");
}
