//! The lab window: the stage, a screen (Impulse's window or the kit's gallery) and the tweaks in a popup over it,
//! all drawn with `design`.

pub mod icons;
mod impulse;
mod showcase;
mod tweaks;

use std::{
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

use gpui_kit::{
    App, AppContext, Context, Entity, FocusHandle, Global, IntoElement, KeyBinding, ObjectFit, Render, Window, actions, div, img,
    prelude::*,
};
use serde_json::{Map, Value};

use crate::design::{
    self, Knobs, Text, tokens,
    widgets::{stage, styled},
};
use impulse::ImpulseScreen;

actions!(lab, [ToggleTweaks, CloseTweaks]);

pub fn bind_keys(cx: &mut App) {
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
        // Keys reach the lab's actions only through a focused element.
        let focus = cx.focus_handle();
        focus.focus(window, cx);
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
        styled(div(), Text::Body, t)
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
            .child(stage(cx))
            .when_some(self.wall.clone(), |root, wall| {
                root.child(div().absolute().top_0().left_0().size_full().child(img(wall).size_full().object_fit(ObjectFit::Cover)))
            })
            .child(div().absolute().size_full().flex().child(screen))
            .when(self.tweaks, |root| root.child(self.tweaks_popup(cx)))
    }
}

/// Built-in looks, each a partial file over the defaults.
pub const PRESETS: [(&str, &str); 2] = [("Web", "{}"), ("Impulse", include_str!("../../themes/impulse.json"))];

/// Where the knobs are kept: `theme.json` in the working directory.
pub struct ThemeFile(PathBuf);

impl Global for ThemeFile {}

impl ThemeFile {
    pub fn beside_cwd() -> Self {
        Self(PathBuf::from("theme.json"))
    }

    /// The saved knobs, then `LAB_KNOBS` over them; a missing or broken file is the defaults.
    pub fn load(&self) -> Knobs {
        let mut knobs = fs::read_to_string(&self.0).ok().and_then(|json| merge(&Knobs::default(), &json)).unwrap_or_default();
        if let Ok(over) = std::env::var("LAB_KNOBS") {
            knobs = merge(&knobs, &over).unwrap_or(knobs);
        }
        knobs
    }
}

/// A partial JSON laid over `knobs`: only the keys it names change, nested ones too.
fn merge(knobs: &Knobs, json: &str) -> Option<Knobs> {
    let mut value = serde_json::to_value(knobs).ok()?;
    let Value::Object(mut over) = serde_json::from_str(json).ok()? else { return None };
    upgrade(&mut over);
    patch(&mut value, Value::Object(over));
    serde_json::from_value(value).ok()
}

/// The first version's keys: `tint` was on or off, `font` the body's size.
fn upgrade(over: &mut Map<String, Value>) {
    if let Some(on) = over.get("tint").and_then(Value::as_bool) {
        over.insert("tint".into(), Value::from(if on { 1. } else { 0. }));
    }
    if let Some(size) = over.remove("font").filter(Value::is_number) {
        over.entry("text").or_insert(size);
    }
}

/// Objects merge key by key; anything else replaces.
fn patch(into: &mut Value, over: Value) {
    match (into, over) {
        (Value::Object(into), Value::Object(over)) => {
            for (key, value) in over {
                patch(into.entry(key).or_insert(Value::Null), value);
            }
        }
        (into, over) => *into = over,
    }
}

/// Every knob change: applied at once, then kept.
pub fn tweak(cx: &mut App, edit: impl FnOnce(&mut Knobs)) {
    let mut knobs = tokens(cx).knobs.clone();
    edit(&mut knobs);
    apply(cx, knobs);
}

pub fn apply(cx: &mut App, knobs: Knobs) {
    // A drag past a slider's end sends the same value on every move.
    if tokens(cx).knobs == knobs {
        return;
    }
    let json = serde_json::to_string_pretty(&knobs);
    design::set(cx, knobs);
    if let Ok(json) = json {
        let _ = fs::write(&cx.global::<ThemeFile>().0, json);
    }
}

/// Saves the window's frame once it has settled, then quits.
#[cfg(feature = "shot")]
pub fn shoot(window: gpui_kit::AnyWindowHandle, path: PathBuf, cx: &mut App) {
    cx.spawn(async move |cx| {
        cx.background_executor().timer(std::time::Duration::from_millis(700)).await;
        let shot = window.update(cx, |_, window, _| window.render_to_image());
        match shot {
            Ok(Ok(image)) => image.save(&path).expect("shot saves"),
            other => eprintln!("no shot: {:?}", other.map(|result| result.err())),
        }
        cx.update(|cx| cx.quit());
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::knobs::{Mode, Style, Surface};

    #[test]
    fn every_preset_parses_whole() {
        for (name, json) in PRESETS {
            assert!(merge(&Knobs::default(), json).is_some(), "{name}");
        }
        let impulse = merge(&Knobs::default(), PRESETS[1].1).unwrap();
        assert_eq!((impulse.style, impulse.radius), (Style::Hud, 0.));
    }

    #[test]
    fn a_partial_json_changes_only_its_keys() {
        let knobs = Knobs { mode: Mode::Light, ..Knobs::default() };
        let merged = merge(&knobs, r#"{ "surface": "glass" }"#).unwrap();
        assert_eq!(merged, Knobs { surface: Surface::Glass, ..knobs });
    }

    #[test]
    fn a_first_version_file_keeps_its_look() {
        let knobs = merge(&Knobs::default(), r#"{ "mode": "light", "tint": false, "font": 18 }"#).unwrap();
        assert_eq!((knobs.mode, knobs.tint, knobs.text), (Mode::Light, 0., 18.));
        assert_eq!(knobs.font, Knobs::default().font);
    }

    #[test]
    fn a_nested_key_keeps_its_siblings() {
        let knobs = Knobs::default();
        let merged = merge(&knobs, r#"{ "accent": { "h": 30 }, "mode": "light" }"#).unwrap();
        assert_eq!(merged.mode, Mode::Light);
        assert_eq!((merged.accent.h, merged.accent.l, merged.accent.c), (30., knobs.accent.l, knobs.accent.c));
    }
}
