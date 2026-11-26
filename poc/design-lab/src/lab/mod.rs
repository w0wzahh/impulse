//! The lab window: the stage, a screen (Impulse's window or the kit's gallery) and the tweaks in a popup over it,
//! all drawn with `design`.

pub mod document;
pub mod icons;
mod impulse;
mod showcase;
mod tweaks;

use std::{path::Path, rc::Rc, sync::Arc};

use crate::design::{
    Text, tokens,
    widgets::{navigable, overlay, stage, styled},
};
use gpui_kit::{
    App, AppContext, Context, Entity, FocusHandle, IntoElement, KeyBinding, ObjectFit, Render, Window, actions, div, img, prelude::*,
};
use impulse::ImpulseScreen;

actions!(lab, [ToggleTweaks, CloseTweaks]);

pub fn bind_keys(cx: &mut App) {
    crate::design::widgets::bind_keys(cx);
    cx.bind_keys([KeyBinding::new("cmd-,", ToggleTweaks, Some("Lab")), KeyBinding::new("escape", CloseTweaks, Some("Lab"))]);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Impulse,
    Kit,
}

pub struct Lab {
    screen: Screen,
    /// The tweaks popup is open.
    tweaks: bool,
    focus: FocusHandle,
    impulse: Entity<ImpulseScreen>,
    /// `LAB_WALL`: a picture over the stage, to judge glass over something busy.
    wall: Option<Arc<Path>>,
    // The gallery's sample state: what a real app would keep.
    picked_row: usize,
    toggles: [bool; 3],
}

impl Lab {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let lab = cx.weak_entity();
        let toggle = Rc::new(move |_: &mut Window, cx: &mut App| drop(lab.update(cx, |lab, cx| lab.toggle_tweaks(cx))));
        let impulse = cx.new(|cx| ImpulseScreen::new(toggle, window, cx));
        // Keys reach the lab's actions only through a focused element, so a control closed under focus hands it back.
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        cx.on_focus_lost(window, |lab, window, cx| lab.focus.focus(window, cx)).detach();
        let tweaks = std::env::var_os("LAB_TWEAKS").is_some();
        let wall = std::env::var_os("LAB_WALL").map(|path| Arc::from(Path::new(&path)));
        Self { screen: Screen::Impulse, tweaks, focus, impulse, wall, picked_row: 0, toggles: [true, false, true] }
    }

    fn toggle_tweaks(&mut self, cx: &mut Context<Self>) {
        self.tweaks = !self.tweaks;
        if self.tweaks {
            self.impulse.update(cx, |screen, cx| screen.close_menu(cx));
        }
        cx.notify();
    }
}

impl Render for Lab {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let screen = match self.screen {
            Screen::Impulse => self.impulse.clone().into_any_element(),
            Screen::Kit => self.showcase(cx).into_any_element(),
        };
        navigable(styled(div(), Text::Body, t))
            .track_focus(&self.focus)
            .key_context("Lab")
            .on_action(cx.listener(|lab, _: &ToggleTweaks, _, cx| lab.toggle_tweaks(cx)))
            .on_action(cx.listener(|lab, _: &CloseTweaks, _, cx| {
                lab.tweaks = false;
                cx.notify();
            }))
            .size_full()
            .relative()
            .text_color(t.color.text_2)
            .child(stage("stage", cx))
            .when_some(self.wall.clone(), |root, wall| {
                root.child(div().absolute().top_0().left_0().size_full().child(img(wall).size_full().object_fit(ObjectFit::Cover)))
            })
            .child(div().absolute().size_full().flex().child(screen))
            .when(self.tweaks, |root| root.child(overlay(self.tweaks_popup(cx))))
    }
}

/// Saves the window's frame once it has settled, then quits; `LAB_KEYS="tab tab right"` types those keys first.
#[cfg(feature = "shot")]
pub fn shoot(window: gpui_kit::AnyWindowHandle, path: std::path::PathBuf, cx: &mut App) {
    // `Keystroke::parse` takes a static: a shot runs once.
    let keys: Vec<_> = std::env::var("LAB_KEYS")
        .unwrap_or_default()
        .leak()
        .split_whitespace()
        .filter_map(|key| gpui_kit::Keystroke::parse(key).ok())
        .collect();
    cx.spawn(async move |cx| {
        use std::time::Duration;
        // Keys need the first frame's tab stops; a first run after a build compiles its shaders.
        cx.background_executor().timer(Duration::from_millis(if keys.is_empty() { 700 } else { 2000 })).await;
        for key in keys {
            // Tab walks the last frame's stops, and the shot takes the last frame drawn: frames between. Enter and Space
            // press on the key's release.
            let _ = window.update(cx, |_, window, cx| {
                window.dispatch_keystroke(key.clone(), cx);
                window.dispatch_event(gpui_kit::PlatformInput::KeyUp(gpui_kit::KeyUpEvent { keystroke: key }), cx);
            });
            cx.background_executor().timer(Duration::from_millis(300)).await;
        }
        let shot = window.update(cx, |_, window, _| window.render_to_image());
        match shot {
            Ok(Ok(image)) => image.save(&path).expect("shot saves"),
            other => eprintln!("no shot: {:?}", other.map(|result| result.err())),
        }
        cx.update(|cx| cx.quit());
    })
    .detach();
}
