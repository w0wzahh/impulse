//! The lab window: the stage, a screen (Impulse's window or the kit's gallery) and the tweaks in a popup over it,
//! all drawn with `design`.

use std::{fs, rc::Rc};

use crate::{form, guide::LabGuide, impulse::ImpulseScreen, tours, tweaks, video};
use gpui_kit::{
    App, AppContext, Context, Entity, FocusHandle, IntoElement, KeyBinding, Render, StyleRefinement, Window, actions, div, prelude::*,
};
use tweak_ui::{
    Part, Stage, Text, look, part, tokens,
    tour::{TourEvent, Tours},
    widgets::{Dismiss, navigable, overlay, styled},
};

actions!(lab, [ToggleTweaks]);

pub fn bind_keys(cx: &mut App) {
    tweak_ui::widgets::bind_keys(cx);
    cx.bind_keys([KeyBinding::new("cmd-,", ToggleTweaks, Some("Gallery"))]);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Screen {
    Impulse,
    Kit,
}

/// `theme.json` in the working directory, `LAB_KNOBS` over it for the run.
pub fn open_look(cx: &mut App) {
    const FILE: &str = "theme.json";
    let session = std::env::var("LAB_KNOBS").ok();
    look::open(cx, fs::read_to_string(FILE).ok().as_deref(), session.as_deref(), |json, _| drop(fs::write(FILE, json)));
}

pub struct Gallery {
    pub(crate) screen: Screen,
    /// The tweaks popup is open, and its stage menu.
    pub(crate) tweaks: bool,
    pub(crate) stage_menu: bool,
    pub(crate) focus: FocusHandle,
    pub(crate) impulse: Entity<ImpulseScreen>,
    pub(crate) stage: Entity<Stage>,
    /// Over everything, pops included.
    pub(crate) tours: Entity<Tours>,
    /// The tours done: the catalog marks them.
    pub(crate) finished: Vec<&'static str>,
    /// The tweaks popup drawn apart: a video frame redraws the root, not it.
    pub(crate) tweaks_part: Entity<Part>,
    // The gallery's sample state: what a real app would keep.
    pub(crate) picked_row: usize,
    pub(crate) toggles: [bool; 3],
    pub(crate) form: form::Form,
}

impl Gallery {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let lab = cx.weak_entity();
        let toggle = Rc::new(move |_: &mut Window, cx: &mut App| drop(lab.update(cx, |lab, cx| lab.show_tweaks(!lab.tweaks, cx))));
        let impulse = cx.new(|cx| ImpulseScreen::new(toggle, window, cx));
        let stage = cx.new(|cx| Stage::new(video::player(), window, cx));
        let guide = LabGuide(cx.weak_entity());
        let tours = cx.new(|cx| Tours::new(guide, window, cx));
        cx.subscribe(&tours, |lab, _, event: &TourEvent, cx| {
            if let TourEvent::Finished(id) = *event {
                lab.finished.push(id);
                cx.notify();
            }
        })
        .detach();
        // Keys reach the lab's actions only through a focused element, so a control closed under focus hands it back.
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        cx.on_focus_lost(window, |lab, window, cx| lab.focus.focus(window, cx)).detach();
        let tweaks = std::env::var_os("LAB_TWEAKS").is_some();
        if let Some(tour) = std::env::var("LAB_TOUR").ok().and_then(|id| tours::TOURS.into_iter().find(|tour| tour.id == id)) {
            tours.update(cx, |tours, cx| tours.start(tour, cx));
        }
        let tweaks_part = part(cx, |lab, _, cx| lab.tweaks_popup(cx).into_any_element());
        let form = form::Form::new(window, cx);
        Self {
            screen: Screen::Impulse,
            tweaks,
            stage_menu: false,
            focus,
            impulse,
            stage,
            tours,
            finished: Vec::new(),
            tweaks_part,
            picked_row: 0,
            toggles: [true, false, true],
            form,
        }
    }

    /// Opens or closes the tweaks, their stage menu closed.
    pub(crate) fn show_tweaks(&mut self, open: bool, cx: &mut Context<Self>) {
        (self.tweaks, self.stage_menu) = (open, false);
        if open {
            self.impulse.update(cx, |screen, cx| screen.close_menu(cx));
        }
        cx.notify();
    }
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let screen = match self.screen {
            Screen::Impulse => self.impulse.clone().into_any_element(),
            Screen::Kit => self.showcase(cx).into_any_element(),
        };
        navigable(styled(div(), Text::Body, t))
            .track_focus(&self.focus)
            .key_context("Gallery")
            .on_action(cx.listener(|lab, _: &ToggleTweaks, _, cx| lab.show_tweaks(!lab.tweaks, cx)))
            .on_action(cx.listener(|lab, _: &Dismiss, _, cx| lab.show_tweaks(false, cx)))
            .size_full()
            .relative()
            .text_color(t.color.text_2)
            .child(self.stage.clone().cached(StyleRefinement::default().absolute().top_0().left_0().size_full()))
            .child(div().absolute().size_full().flex().child(screen))
            .when(self.tweaks, |root| root.child(overlay(self.tweaks_part.clone().cached(tweaks::place(cx)))))
            .child(Tours::layer(&self.tours))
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
