//! The theme being edited: `theme.json` as the user wrote it, `LAB_KNOBS` over it for this run. Only the file's patch
//! is saved, so a key the user never touched keeps following its preset.

use std::{fs, path::PathBuf};

use gpui_kit::{App, Global};
use tweak_theme::{Knobs, Patch, base, changes, extending, parse, read, resolve, stored};

use crate::design;

struct Document {
    path: PathBuf,
    file: Patch,
    session: Patch,
    knobs: Knobs,
}

impl Global for Document {}

/// Reads `theme.json` in the working directory and publishes its theme.
pub fn open(cx: &mut App) {
    let path = PathBuf::from("theme.json");
    let file = fs::read_to_string(&path).ok().and_then(|json| stored(&json)).unwrap_or_else(base);
    let session = std::env::var("LAB_KNOBS").ok().and_then(|json| parse(&json)).unwrap_or_default();
    cx.set_global(Document { path, file, session, knobs: Knobs::default() });
    publish(cx);
}

/// The knobs on screen, file and session together.
pub fn knobs(cx: &App) -> &Knobs {
    &cx.global::<Document>().knobs
}

/// The file as it is saved.
pub fn json(cx: &App) -> Option<String> {
    serde_json::to_string_pretty(&cx.global::<Document>().file).ok()
}

/// A knob change: applied at once, then kept.
pub fn tweak(cx: &mut App, edit: impl FnOnce(&mut Knobs)) {
    let doc = cx.global_mut::<Document>();
    let mut knobs = doc.knobs.clone();
    edit(&mut knobs);
    // A drag past a slider's end sends the same value on every move.
    if knobs == doc.knobs {
        return;
    }
    let delta = changes(&doc.knobs, &knobs);
    // What the user sets wins over `LAB_KNOBS`.
    doc.session.retain(|key, _| !delta.contains_key(key));
    doc.file.extend(delta);
    publish(cx);
    save(cx);
}

/// A new file over `preset`.
pub fn pick(cx: &mut App, preset: &str) {
    replace(cx, extending(preset));
}

/// A pasted theme file replaces this one, as opening it would; anything but a JSON object changes nothing.
pub fn paste(cx: &mut App, json: &str) {
    if let Some(file) = stored(json) {
        replace(cx, file);
    }
}

/// The user's own file, without `LAB_KNOBS`.
fn replace(cx: &mut App, file: Patch) {
    let doc = cx.global_mut::<Document>();
    doc.session.clear();
    doc.file = file;
    publish(cx);
    save(cx);
}

fn publish(cx: &mut App) {
    let doc = cx.global::<Document>();
    let (knobs, overrides) = read(&[&doc.file, &doc.session]);
    design::set(cx, &resolve(&knobs, &overrides));
    cx.global_mut::<Document>().knobs = knobs;
}

fn save(cx: &App) {
    if let Some(json) = json(cx) {
        let _ = fs::write(&cx.global::<Document>().path, json);
    }
}
