//! The knobs, live, in a popup over the screen: every control here writes one knob through `tweak`.

use gpui_kit::{App, ClipboardItem, Context, Div, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, px};

use super::{Lab, PRESETS, Screen, apply, icons::Icon, merge, tweak};
use crate::design::{
    Knobs, Role,
    color::Oklch,
    knobs::{ACCENTS, CONTRAST, Choices, FROST, GROUND, LENS, LIFT, RADIUS, Surface, TEXT, VEIL},
    tokens,
    widgets::{Size, Slider, Variant, button, eyebrow, hint, icon_button, pop, segmented, swatch, title},
};

/// Under the title bar, over the status bar.
const INSET: (f32, f32) = (60., 40.);

impl Lab {
    pub(super) fn tweaks_popup(&self, cx: &Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let screens = [Screen::Impulse, Screen::Kit];
        let current = screens.iter().position(|&screen| screen == self.screen).unwrap_or(0);
        let this = cx.weak_entity();
        let header = div().flex().items_center().justify_between().child(title("Tweaks", cx)).child(
            icon_button("close-tweaks", Icon::Close.svg(12., t.color.text_3), 28., cx).on_click(cx.listener(|lab, _, _, cx| {
                lab.tweaks = false;
                cx.notify();
            })),
        );
        let screen = segmented(
            "screen",
            ["Impulse", "Kit"],
            current,
            move |at, window, cx| {
                this.update(cx, |lab, cx| {
                    lab.screen = screens[at];
                    // The focused field may be on the screen that goes: the keys come back to the lab.
                    lab.focus.focus(window, cx);
                    cx.notify();
                })
                .ok();
            },
            cx,
        );
        pop(cx)
            .id("tweaks")
            .absolute()
            .top(px(INSET.0))
            .bottom(px(INSET.1))
            .right(t.u(3.))
            .w(px(320.))
            .p(t.u(4.))
            .flex()
            .flex_col()
            .gap(t.u(5.))
            .occlude()
            .overflow_y_scroll()
            .child(header)
            .child(group("SCREEN", cx).child(screen))
            .children(knobs(cx))
    }
}

/// Every knob's control, in the popup's order.
fn knobs(cx: &App) -> Vec<Div> {
    let t = tokens(cx);
    let knobs = &t.knobs;
    let (accent, picked) = (knobs.accent, knobs.accent.hex());
    vec![
        group("PRESET", cx).child(div().flex().gap(px(6.)).children(PRESETS.iter().map(|&(name, json)| {
            button(name, name, Variant::Outline, Role::Neutral, Size::Sm, cx).on_click(move |_, _, cx| {
                apply(cx, merge(&Knobs::default(), json).expect("presets parse"));
            })
        }))),
        group("ACCENT", cx)
            .child(div().flex().flex_wrap().gap(px(6.)).children(ACCENTS.iter().enumerate().map(|(index, &hex)| {
                let preset = Oklch::from_hex(hex);
                swatch(("accent", index), preset, picked == hex, cx).on_click(move |_, _, cx| tweak(cx, |knobs| knobs.accent = preset))
            })))
            .child(range("Lightness", accent.l, (0.3, 0.95), 2, |k, v| k.accent.l = v, cx))
            .child(range("Chroma", accent.c, (0., 0.37), 3, |k, v| k.accent.c = v, cx))
            .child(range("Hue", accent.h, (0., 360.), 0, |k, v| k.accent.h = v, cx)),
        group("MODE", cx).child(pick("mode", knobs.mode, |k, v| k.mode = v, cx)),
        range("Contrast", knobs.contrast, CONTRAST, 2, |k, v| k.contrast = v, cx),
        range("Ground: the page's lightness", knobs.ground, GROUND, 3, |k, v| k.ground = v, cx),
        range("Lift: panels off the page", knobs.lift, LIFT, 2, |k, v| k.lift = v, cx),
        range("Tint: the accent's hue in the greys", knobs.tint, (0., 1.), 2, |k, v| k.tint = v, cx),
        group("STYLE", cx).child(pick("style", knobs.style, |k, v| k.style = v, cx)),
        // Translucent faces are tuned to what lies behind them.
        group("SURFACE", cx)
            .child(pick("surface", knobs.surface, |k, v| k.surface = v, cx))
            .when(knobs.surface != Surface::Flat, |group| {
                group
                    .child(range("Veil: its own color over the stage", knobs.veil, VEIL, 2, |k, v| k.veil = v, cx))
                    .child(range("Frost: the blur behind", knobs.frost, FROST, 0, |k, v| k.frost = v, cx))
                    .child(range("Pop veil: menus, dialogs", knobs.pop_veil, VEIL, 2, |k, v| k.pop_veil = v, cx))
                    .child(range("Pop frost", knobs.pop_frost, FROST, 0, |k, v| k.pop_frost = v, cx))
            })
            .when(knobs.surface == Surface::Glass, |group| {
                group.child(range("Lens: the edge's bend", knobs.lens, LENS, 0, |k, v| k.lens = v, cx))
            }),
        group("STAGE", cx).child(pick("stage", knobs.stage, |k, v| k.stage = v, cx)),
        group("DENSITY", cx).child(pick("density", knobs.density, |k, v| k.density = v, cx)),
        group("SHAPE", cx).child(range("Radius", knobs.radius, RADIUS, 0, |k, v| k.radius = v, cx)).child(range(
            "Text",
            knobs.text,
            TEXT,
            1,
            |k, v| k.text = v,
            cx,
        )),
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
    ]
}

fn group(name: &'static str, cx: &App) -> Div {
    div().flex().flex_col().gap(tokens(cx).u(2.)).child(eyebrow(name, cx))
}

fn pick<T: Choices>(id: &'static str, current: T, set: fn(&mut Knobs, T), cx: &App) -> Div {
    let at = T::ALL.iter().position(|&option| option == current).unwrap_or(0);
    segmented(id, T::ALL.iter().map(|option| option.label()), at, move |at, _, cx| tweak(cx, |knobs| set(knobs, T::ALL[at])), cx)
}

fn range(name: &'static str, value: f32, bounds: (f32, f32), decimals: usize, set: fn(&mut Knobs, f32), cx: &App) -> Div {
    let shown = SharedString::from(format!("{value:.decimals$}"));
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(div().flex().justify_between().child(hint(name, cx)).child(hint(shown, cx).text_color(tokens(cx).color.text_2)))
        .child(Slider::new(name, value, bounds, move |value, _, cx| tweak(cx, |knobs| set(knobs, value))))
}
