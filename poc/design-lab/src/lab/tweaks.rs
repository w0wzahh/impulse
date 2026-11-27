//! The knobs, live, in a popup over the screen: every control here writes one knob through `tweak`.

use std::{path::Path, sync::Arc};

use gpui_kit::{
    App, ClipboardItem, Context, Div, IntoElement, ParentElement, PathPromptOptions, SharedString, StyleRefinement, Styled, WeakEntity,
    div, prelude::*, px,
};

use tweak_theme::{
    ACCENTS, Accent, BLUR, CONTRAST, Choices, FROST, GROUND, Knobs, LENS, LIFT, Oklch, PRESETS, RADIUS, Stage, Surface, TEXT, VEIL,
};

use super::{
    Lab, Screen,
    document::{self, tweak},
    icons::Icon,
    tours::{self, TOURS},
};
use crate::design::{
    Role, Text, hsla, tokens,
    tour::Tours,
    widgets::{
        Dropdown, MenuEvent, Press, Size, Slider, Variant, anchor, button, eyebrow, frame, hint, icon_button, pop, segmented, swatch,
        switch, text, title,
    },
};

/// Under the title bar, over the status bar.
const INSET: (f32, f32) = (60., 40.);
/// A video stage's frame cap.
const FPS: (f32, f32) = (1., 60.);

/// Where the popup sits: its part's size comes from here, not from what it draws.
pub(super) fn place(cx: &App) -> StyleRefinement {
    StyleRefinement::default().absolute().top(px(INSET.0)).bottom(px(INSET.1)).right(tokens(cx).u(3.)).w(px(320.))
}

impl Lab {
    pub(super) fn tweaks_popup(&self, cx: &Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let screens = [Screen::Impulse, Screen::Kit];
        let current = screens.iter().position(|&screen| screen == self.screen).unwrap_or(0);
        let this = cx.weak_entity();
        let header = div().flex().items_center().justify_between().child(title("Tweaks", cx)).child(
            icon_button("close-tweaks", "Close tweaks", Icon::Close.svg(12., t.color.text_3), 28., cx)
                .on_press(cx.listener(|lab, _, _, cx| lab.show_tweaks(false, cx))),
        );
        // The pick keeps the focus: it stays mounted while the screens swap.
        let screen = segmented("screen", "Screen", ["Impulse", "Kit"], current, move |at, _, cx| {
            this.update(cx, |lab, cx| {
                lab.screen = screens[at];
                cx.notify();
            })
            .ok();
        });
        pop(cx)
            .id("tweaks")
            .size_full()
            .p(t.u(4.))
            .flex()
            .flex_col()
            .gap(t.u(5.))
            .occlude()
            .overflow_y_scroll()
            .child(header)
            .child(group("SCREEN", cx).child(screen))
            .child(self.tours_group(cx))
            .children(self.knobs(cx))
    }

    /// The catalog: a help section would list these by topic.
    fn tours_group(&self, cx: &Context<Self>) -> Div {
        let starts = TOURS.iter().enumerate().map(|(at, &tour)| {
            let runner = self.tours.clone();
            let (variant, role) =
                if self.finished.contains(&tour.id) { (Variant::Soft, Role::Accent) } else { (Variant::Outline, Role::Neutral) };
            button(("tour", at), tours::text(tour.id, "title"), variant, role, Size::Sm, cx)
                .on_press(move |_, _, cx| runner.update(cx, |runner, cx| runner.start(tour, cx)))
        });
        group("TOURS", cx).child(div().flex().flex_col().items_start().gap(px(6.)).children(starts))
    }

    /// Every knob's control, in the popup's order.
    fn knobs(&self, cx: &Context<Self>) -> Vec<Div> {
        let knobs = document::knobs(cx);
        // The sliders show the accent drawn; a drag from `auto` sets it.
        let (auto, accent) = (knobs.accent == Accent::AUTO, document::accent(cx));
        let picked = (!auto).then(|| accent.hex());
        let (variant, role) = if auto { (Variant::Soft, Role::Accent) } else { (Variant::Outline, Role::Neutral) };
        vec![
            group("PRESET", cx).child(div().flex().gap(px(6.)).children(PRESETS.iter().map(|&(name, _)| {
                let label = name[..1].to_uppercase() + &name[1..];
                button(name, label, Variant::Outline, Role::Neutral, Size::Sm, cx).on_press(move |_, _, cx| document::pick(cx, name))
            }))),
            group("ACCENT", cx)
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(6.))
                        .children(ACCENTS.iter().enumerate().map(|(index, &hex)| {
                            let preset = Oklch::from_hex(hex);
                            swatch(("accent", index), format!("#{hex:06X}"), hsla(preset.into()), picked == Some(hex), cx)
                                .on_press(move |_, _, cx| tweak(cx, |knobs| knobs.accent = Accent::Set(preset)))
                        }))
                        .child(
                            button("accent-auto", "Auto", variant, role, Size::Sm, cx)
                                .on_press(|_, _, cx| tweak(cx, |knobs| knobs.accent = Accent::AUTO)),
                        ),
                )
                .child(range("Lightness", accent.l, (0.3, 0.95), 2, move |k, v| k.accent = Accent::Set(accent.with_l(v)), cx))
                .child(range("Chroma", accent.c, (0., 0.37), 3, move |k, v| k.accent = Accent::Set(accent.with_c(v)), cx))
                .child(range("Hue", accent.h, (0., 360.), 0, move |k, v| k.accent = Accent::Set(Oklch { h: v, ..accent }), cx)),
            group("MODE", cx).child(pick("mode", knobs.mode, |k, v| k.mode = v)),
            range("Contrast", knobs.contrast, CONTRAST, 2, |k, v| k.contrast = v, cx),
            range("Ground: the page's lightness", knobs.ground, GROUND, 3, |k, v| k.ground = v, cx),
            range("Lift: panels off the page", knobs.lift, LIFT, 2, |k, v| k.lift = v, cx),
            range("Tint: the accent's hue in the greys", knobs.tint, (0., 1.), 2, |k, v| k.tint = v, cx),
            group("STYLE", cx).child(pick("style", knobs.style, |k, v| k.style = v)),
            // Translucent faces are tuned to what lies behind them.
            group("SURFACE", cx)
                .child(pick("surface", knobs.surface, |k, v| k.surface = v))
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
            group("STAGE", cx)
                .child(self.stage_menu(knobs.stage, cx))
                .when(matches!(knobs.stage, Stage::Image | Stage::Video), |group| self.media(knobs, group, cx)),
            group("DENSITY", cx).child(pick("density", knobs.density, |k, v| k.density = v)),
            group("SHAPE", cx)
                .child(range("Radius", knobs.radius, RADIUS, 0, |k, v| k.radius = v, cx))
                .child(range("Text", knobs.text, TEXT, 1, |k, v| k.text = v, cx))
                .child(
                    div().flex().items_center().justify_between().child(hint("Nose: a pop points at its target", cx)).child(
                        switch("nose", "Nose", knobs.nose, cx).on_press(move |_, _, cx| tweak(cx, |knobs| knobs.nose = !knobs.nose)),
                    ),
                ),
            group("THEME FILE", cx).child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(6.))
                    .child(button("copy", "Copy JSON", Variant::Soft, Role::Accent, Size::Sm, cx).on_press(|_, _, cx| {
                        if let Some(json) = document::json(cx) {
                            cx.write_to_clipboard(ClipboardItem::new_string(json));
                        }
                    }))
                    .child(button("paste", "Paste", Variant::Outline, Role::Neutral, Size::Sm, cx).on_press(|_, _, cx| {
                        if let Some(json) = cx.read_from_clipboard().and_then(|item| item.text()) {
                            document::paste(cx, &json);
                        }
                    })),
            ),
        ]
    }

    /// Six options: a segmented row would not fit the popup.
    fn stage_menu(&self, current: Stage, cx: &Context<Self>) -> Dropdown {
        let t = tokens(cx);
        let trigger = |label| {
            frame(cx)
                .id("stage-menu")
                .h(px(30.))
                .flex()
                .items_center()
                .justify_between()
                .px(t.u(2.5))
                .cursor_pointer()
                .child(text(Text::Field, label, cx))
                .child(Icon::ChevronDown.svg(11., t.color.text_3))
        };
        let at = Stage::ALL.iter().position(|&stage| stage == current).unwrap_or(0);
        let this = cx.weak_entity();
        Dropdown::new(trigger, "Stage", Stage::ALL.iter().map(|stage| stage.label()), at, move |event, _, cx| {
            if let MenuEvent::Pick(at) = event {
                tweak(cx, |knobs| knobs.stage = Stage::ALL[at]);
            }
            this.update(cx, |lab, cx| {
                lab.stage_menu = matches!(event, MenuEvent::Open(true));
                cx.notify();
            })
            .ok();
        })
        .open(self.stage_menu)
        .width(px(160.))
        .anchor(tours::anchor::STAGE)
    }

    /// An image or video stage's file, its blur or frame cap, and its dim.
    fn media(&self, knobs: &Knobs, group: Div, cx: &Context<Self>) -> Div {
        let name = knobs.media.as_deref().and_then(|path| Path::new(path).file_name()).map(|name| name.to_string_lossy().into_owned());
        let file = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(6.))
            .child(hint(name.unwrap_or_else(|| "No file".into()), cx).min_w_0().truncate())
            .child(anchor(
                tours::anchor::MEDIA,
                button("media", "Choose file", Variant::Outline, Role::Neutral, Size::Sm, cx).on_press({
                    let runner = self.tours.downgrade();
                    move |_, _, cx| choose(runner.clone(), cx)
                }),
            ));
        let pace = if knobs.stage == Stage::Video {
            let this = cx.weak_entity();
            // Whole frames: the shown value is rounded, so the thumb snaps to it.
            let cap = Slider::new("max-fps", "Max fps", self.max_fps as f32, FPS, move |fps, _, cx| {
                this.update(cx, |lab, cx| lab.set_max_fps(fps.round() as u32, cx)).ok();
            });
            labeled("Max fps", self.max_fps.to_string(), cap, cx)
        } else {
            range("Blur", knobs.blur, BLUR, 0, |k, v| k.blur = v, cx)
        };
        let dim = range("Dim: the page's color over it", knobs.dim, (0., 1.), 2, |k, v| k.dim = v, cx);
        group.child(file).child(pace).child(anchor(tours::anchor::DIM, dim))
    }
}

/// The stage's file, from the system's picker; a tour waiting for one goes on, the same file too.
fn choose(runner: WeakEntity<Tours>, cx: &mut App) {
    let chosen = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: false, prompt: None });
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(paths))) = chosen.await else { return };
        if let Some(path) = paths.first().and_then(|path| path.to_str()) {
            let path: Arc<str> = path.into();
            cx.update(|cx| {
                tweak(cx, |knobs| knobs.media = Some(path));
                runner.update(cx, |runner, cx| runner.signal(tours::signal::MEDIA, cx)).ok();
            });
        }
    })
    .detach();
}

fn group(name: &'static str, cx: &App) -> Div {
    div().flex().flex_col().gap(tokens(cx).u(2.)).child(eyebrow(name, cx))
}

fn pick<T: Choices>(id: &'static str, current: T, set: fn(&mut Knobs, T)) -> impl IntoElement + use<T> {
    let at = T::ALL.iter().position(|&option| option == current).unwrap_or(0);
    segmented(id, id, T::ALL.iter().map(|option| option.label()), at, move |at, _, cx| tweak(cx, |knobs| set(knobs, T::ALL[at])))
}

fn range(name: &'static str, value: f32, bounds: (f32, f32), decimals: usize, set: impl Fn(&mut Knobs, f32) + 'static, cx: &App) -> Div {
    let slider = Slider::new(name, name, value, bounds, move |value, _, cx| tweak(cx, |knobs| set(knobs, value)));
    labeled(name, format!("{value:.decimals$}"), slider, cx)
}

fn labeled(name: &'static str, shown: String, slider: Slider, cx: &App) -> Div {
    let shown = hint(SharedString::from(shown), cx).text_color(tokens(cx).color.text_2);
    div().flex().flex_col().gap(px(4.)).child(div().flex().justify_between().child(hint(name, cx)).child(shown)).child(slider)
}
