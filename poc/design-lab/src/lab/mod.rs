//! The lab window: the stage, a sample screen and the tweaks panel, all drawn with `design`.

mod showcase;
mod tweaks;

use std::{fs, path::PathBuf};

use gpui_kit::{App, Context, Global, IntoElement, ParentElement, Render, Styled, Window, div};
use serde_json::Value;

use crate::design::{self, Knobs, tokens, widgets::stage};

/// The sample screen's own state: what a real app would keep.
#[derive(Default)]
pub struct Lab {
    picked_row: usize,
    toggles: [bool; 3],
}

impl Render for Lab {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        div()
            .size_full()
            .relative()
            .text_size(t.text(15.))
            .text_color(t.color.text_2)
            .child(stage(cx))
            .child(div().absolute().size_full().flex().child(self.showcase(cx)).child(tweaks::panel(cx)))
    }
}

/// Where the knobs are kept: `theme.json` in the working directory.
pub struct ThemeFile(PathBuf);

impl Global for ThemeFile {}

impl ThemeFile {
    pub fn beside_cwd() -> Self {
        Self(PathBuf::from("theme.json"))
    }

    /// The saved knobs, then `LAB_KNOBS` over them; a missing or broken file is the defaults.
    pub fn load(&self) -> Knobs {
        let mut knobs = fs::read_to_string(&self.0).ok().and_then(|json| serde_json::from_str(&json).ok()).unwrap_or_default();
        if let Ok(over) = std::env::var("LAB_KNOBS") {
            knobs = merge(knobs, &over).unwrap_or(knobs);
        }
        knobs
    }
}

/// A partial JSON laid over `knobs`: only the keys it names change, nested ones too.
fn merge(knobs: Knobs, json: &str) -> Option<Knobs> {
    let mut value = serde_json::to_value(knobs).ok()?;
    let over: Value = serde_json::from_str(json).ok()?;
    if !over.is_object() {
        return None;
    }
    patch(&mut value, over);
    serde_json::from_value(value).ok()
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
    let mut knobs = tokens(cx).knobs;
    edit(&mut knobs);
    apply(cx, knobs);
}

pub fn apply(cx: &mut App, knobs: Knobs) {
    // A drag past a slider's end sends the same value on every move.
    if tokens(cx).knobs == knobs {
        return;
    }
    design::set(cx, knobs);
    if let Ok(json) = serde_json::to_string_pretty(&knobs) {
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
    use crate::design::knobs::{Mode, Surface};

    #[test]
    fn a_partial_json_changes_only_its_keys() {
        let knobs = Knobs { mode: Mode::Light, ..Knobs::default() };
        let merged = merge(knobs, r#"{ "surface": "glass" }"#).unwrap();
        assert_eq!(merged, Knobs { surface: Surface::Glass, ..knobs });
    }

    #[test]
    fn a_nested_key_keeps_its_siblings() {
        let knobs = Knobs::default();
        let merged = merge(knobs, r#"{ "accent": { "h": 30 }, "mode": "light" }"#).unwrap();
        assert_eq!(merged.mode, Mode::Light);
        assert_eq!((merged.accent.h, merged.accent.l, merged.accent.c), (30., knobs.accent.l, knobs.accent.c));
    }
}
