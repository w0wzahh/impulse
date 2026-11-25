//! The knobs, live: every control here writes one knob through `tweak`.

use gpui_kit::{App, ClipboardItem, Div, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, px};

use super::{PRESETS, apply, merge, tweak};
use crate::design::{
    Knobs, Role,
    color::Oklch,
    knobs::{ACCENTS, CONTRAST, Choices, GROUND, LIFT, RADIUS, TEXT},
    tokens,
    widgets::{Size, Variant, button, eyebrow, hint, pop, segmented, slider, swatch, title},
};

pub fn panel(cx: &App) -> impl IntoElement {
    let t = tokens(cx);
    let knobs = &t.knobs;
    let (accent, picked) = (knobs.accent, knobs.accent.hex());
    let (gap, pad) = (t.u(5.), t.u(4.));
    pop(cx)
        .id("tweaks")
        .flex_none()
        .w(px(320.))
        .m(pad)
        .p(pad)
        .flex()
        .flex_col()
        .gap(gap)
        .overflow_y_scroll()
        .child(title("Tweaks", cx))
        .child(group("PRESET", cx).child(div().flex().gap(px(6.)).children(PRESETS.iter().map(|&(name, json)| {
            button(name, name, Variant::Outline, Role::Neutral, Size::Sm, cx).on_click(move |_, _, cx| {
                apply(cx, merge(&Knobs::default(), json).expect("presets parse"));
            })
        }))))
        .child(
            group("ACCENT", cx)
                .child(div().flex().flex_wrap().gap(px(6.)).children(ACCENTS.iter().enumerate().map(|(index, &hex)| {
                    let preset = Oklch::from_hex(hex);
                    swatch(("accent", index), preset, picked == hex, cx).on_click(move |_, _, cx| tweak(cx, |knobs| knobs.accent = preset))
                })))
                .child(range("Lightness", accent.l, (0.3, 0.95), 2, |k, v| k.accent.l = v, cx))
                .child(range("Chroma", accent.c, (0., 0.37), 3, |k, v| k.accent.c = v, cx))
                .child(range("Hue", accent.h, (0., 360.), 0, |k, v| k.accent.h = v, cx)),
        )
        .child(group("MODE", cx).child(pick("mode", knobs.mode, |k, v| k.mode = v, cx)))
        .child(range("Contrast", knobs.contrast, CONTRAST, 2, |k, v| k.contrast = v, cx))
        .child(range("Ground: the page's lightness", knobs.ground, GROUND, 3, |k, v| k.ground = v, cx))
        .child(range("Lift: panels off the page", knobs.lift, LIFT, 2, |k, v| k.lift = v, cx))
        .child(range("Tint: the accent's hue in the greys", knobs.tint, (0., 1.), 2, |k, v| k.tint = v, cx))
        .child(group("STYLE", cx).child(pick("style", knobs.style, |k, v| k.style = v, cx)))
        .child(group("SURFACE", cx).child(pick("surface", knobs.surface, |k, v| k.surface = v, cx)))
        .child(group("STAGE", cx).child(pick("stage", knobs.stage, |k, v| k.stage = v, cx)))
        .child(group("DENSITY", cx).child(pick("density", knobs.density, |k, v| k.density = v, cx)))
        .child(group("SHAPE", cx).child(range("Radius", knobs.radius, RADIUS, 0, |k, v| k.radius = v, cx)).child(range(
            "Text",
            knobs.text,
            TEXT,
            1,
            |k, v| k.text = v,
            cx,
        )))
        .child(
            group("THEME FILE", cx).child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(6.))
                    .child(button("copy", "Copy JSON", Variant::Soft, Role::Accent, Size::Sm, cx).on_click(|_, _, cx| {
                        if let Ok(json) = serde_json::to_string_pretty(&tokens(cx).knobs) {
                            cx.write_to_clipboard(ClipboardItem::new_string(json));
                        }
                    }))
                    .child(button("paste", "Paste", Variant::Outline, Role::Neutral, Size::Sm, cx).on_click(|_, _, cx| {
                        let pasted = cx.read_from_clipboard().and_then(|item| item.text());
                        if let Some(knobs) = pasted.and_then(|json| merge(&tokens(cx).knobs, &json)) {
                            apply(cx, knobs);
                        }
                    })),
            ),
        )
}

fn group(name: &'static str, cx: &App) -> Div {
    div().flex().flex_col().gap(tokens(cx).u(2.)).child(eyebrow(name, cx))
}

fn pick<T: Choices>(id: &'static str, current: T, set: fn(&mut Knobs, T), cx: &App) -> Div {
    segmented(id, current, move |value, _, cx| tweak(cx, |knobs| set(knobs, value)), cx)
}

fn range(name: &'static str, value: f32, bounds: (f32, f32), decimals: usize, set: fn(&mut Knobs, f32), cx: &App) -> Div {
    let shown = SharedString::from(format!("{value:.decimals$}"));
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(div().flex().justify_between().child(hint(name, cx)).child(hint(shown, cx).text_color(tokens(cx).color.text_2)))
        .child(slider(name, value, bounds, move |value, _, cx| tweak(cx, |knobs| set(knobs, value)), cx))
}
