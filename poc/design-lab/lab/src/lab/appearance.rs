//! The Appearance settings as Impulse's settings window would show them: in groups, the fine knobs in a folding
//! Advanced that lists a knob only while it does something. Every control writes a knob, as the tweaks do.

use gpui_kit::{App, Context, Div, IntoElement, ParentElement, Styled, div, prelude::*, px};

use tweak_theme::{Accent, BLUR, CONTRAST, FPS, FROST, GROUND, Knobs, LENS, LIFT, Oklch, RADIUS, Stage, Surface, TEXT, VEIL};

use tweak_ui::{
    look::{self, tweak},
    tokens,
    widgets::{Slider, SliderLook, collapsible, eyebrow, hint, name, panel, switch, title},
};

use super::{
    Lab,
    tweaks::{accents, pick, presets, theme_file},
};

/// The real settings page: its window is 640 wide, less the rail's 168.
const PAGE: f32 = 472.;
/// A slider's width in a row.
const BAR: f32 = 200.;

impl Lab {
    pub(super) fn appearance(&self, cx: &Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let knobs = look::knobs(cx);
        let (auto, accent) = (knobs.accent == Accent::AUTO, look::accent(cx));
        let this = cx.weak_entity();
        let advanced = collapsible(name("Advanced", cx))
            .fold("advanced", "Advanced", self.advanced, move |open, _, cx| {
                this.update(cx, |lab, cx| {
                    lab.advanced = open;
                    cx.notify();
                })
                .ok();
            })
            .children(self.fine(knobs, auto, accent, cx));
        let page = div()
            .id("appearance-page")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p(t.u(5.))
            .flex()
            .flex_col()
            .gap(t.u(6.))
            .children(self.basics(knobs, auto, accent, cx))
            .child(advanced);
        let card = panel(cx)
            .w(px(PAGE))
            .h_full()
            .flex()
            .flex_col()
            .child(div().px(t.u(5.)).pt(t.u(5.)).child(title("Appearance", cx)))
            .child(page);
        div().id("appearance").flex_1().min_w_0().flex().justify_center().p(t.u(6.)).child(card)
    }

    /// What most people change.
    fn basics(&self, knobs: &Knobs, auto: bool, accent: Oklch, cx: &Context<Self>) -> Vec<Div> {
        let mut surface = vec![
            row("Surface", "How panels sit over the page", pick("surface", knobs.surface, |k, v| k.surface = v), cx),
            row("Background", "What lies behind everything", self.stage_menu(knobs.stage, cx).w(px(BAR)), cx),
        ];
        if matches!(knobs.stage, Stage::Image | Stage::Video) {
            surface.push(self.file(knobs, cx));
        }
        vec![
            section(
                "THEME",
                [
                    row("Preset", "Where the knobs start from", presets(cx), cx),
                    row("Style", "Soft, or a HUD's capitals and frames", pick("style", knobs.style, |k, v| k.style = v), cx),
                    row("Mode", "Dark or light", pick("mode", knobs.mode, |k, v| k.mode = v), cx),
                ],
                cx,
            ),
            section("ACCENT", [accents(auto, accent, cx)], cx),
            section("SURFACE", surface, cx),
            section(
                "LAYOUT",
                [
                    row("Density", "How much room a control takes", pick("density", knobs.density, |k, v| k.density = v), cx),
                    slider("Text size", "Body text, in px", knobs.text, TEXT, 1, |k, v| k.text = v, cx),
                    slider("Radius", "How round the corners are, in px", knobs.radius, RADIUS, 0, |k, v| k.radius = v, cx),
                ],
                cx,
            ),
            section(
                "MOTION",
                [row("Motion", "How much of the interface moves", pick("motion", knobs.motion, |k, v| k.motion = v), cx)],
                cx,
            ),
        ]
    }

    /// The Advanced's groups: glass and the stage's media only while the surface or the stage uses them.
    fn fine(&self, knobs: &Knobs, auto: bool, accent: Oklch, cx: &Context<Self>) -> Vec<Div> {
        let mut color = vec![
            slider("Contrast", "How strongly text and strokes stand off", knobs.contrast, CONTRAST, 2, |k, v| k.contrast = v, cx),
            slider("Ground", "The page's lightness", knobs.ground, GROUND, 3, |k, v| k.ground = v, cx),
            slider("Lift", "How far panels stand off the page", knobs.lift, LIFT, 2, |k, v| k.lift = v, cx),
            slider("Tint", "The accent's hue in the greys", knobs.tint, (0., 1.), 2, |k, v| k.tint = v, cx),
        ];
        // `auto` follows the theme and has no color of its own to tune.
        if !auto {
            color.extend([
                slider(
                    "Accent lightness",
                    "How light the picked color is",
                    accent.l,
                    (0.3, 0.95),
                    2,
                    move |k, v| k.accent = Accent::Set(accent.with_l(v)),
                    cx,
                ),
                slider(
                    "Accent chroma",
                    "How vivid it is",
                    accent.c,
                    (0., 0.37),
                    3,
                    move |k, v| k.accent = Accent::Set(accent.with_c(v)),
                    cx,
                ),
                slider(
                    "Accent hue",
                    "Where it sits on the color wheel",
                    accent.h,
                    (0., 360.),
                    0,
                    move |k, v| k.accent = Accent::Set(Oklch { h: v, ..accent }),
                    cx,
                ),
            ]);
        }
        let mut parts = vec![section("COLOR", color, cx)];
        if knobs.surface != Surface::Flat {
            let mut glass = vec![
                slider("Veil", "Its own color over what is behind it", knobs.veil, VEIL, 2, |k, v| k.veil = v, cx),
                slider("Frost", "The blur behind it, in px", knobs.frost, FROST, 0, |k, v| k.frost = v, cx),
                slider("Pop veil", "The same for menus and dialogs", knobs.pop_veil, VEIL, 2, |k, v| k.pop_veil = v, cx),
                slider("Pop frost", "And their blur", knobs.pop_frost, FROST, 0, |k, v| k.pop_frost = v, cx),
            ];
            if knobs.surface == Surface::Glass {
                glass.push(slider("Lens", "How far the edge bends what is behind", knobs.lens, LENS, 0, |k, v| k.lens = v, cx));
            }
            parts.push(section("GLASS", glass, cx));
        }
        if matches!(knobs.stage, Stage::Image | Stage::Video) {
            let pace = match knobs.stage {
                // Whole frames: the knob takes the rounded value, so the stick snaps to it.
                Stage::Video => slider("Max fps", "Frames a second the video draws", knobs.fps, FPS, 0, |k, v| k.fps = v.round(), cx),
                _ => slider("Blur", "Over the picture, in px", knobs.blur, BLUR, 0, |k, v| k.blur = v, cx),
            };
            let dim = slider("Dim", "How much of the page's color covers it", knobs.dim, (0., 1.), 2, |k, v| k.dim = v, cx);
            parts.push(section("BACKGROUND", [pace, dim], cx));
        }
        let nose = switch("nose", "Nose", knobs.nose, cx).on_press(|_, _, cx| tweak(cx, |knobs| knobs.nose = !knobs.nose));
        parts.push(section("SHAPE", [row("Nose", "A pop points at its target", nose, cx)], cx));
        parts.push(section("THEME FILE", [theme_file(cx)], cx));
        parts
    }
}

fn section(label: &'static str, rows: impl IntoIterator<Item = Div>, cx: &App) -> Div {
    div().flex().flex_col().gap(tokens(cx).u(3.)).child(eyebrow(label, cx)).children(rows)
}

/// A setting: what it is on the left, its control at the end.
fn row(label: &'static str, about: &'static str, control: impl IntoElement, cx: &App) -> Div {
    let words = div().flex_1().min_w_0().flex().flex_col().gap(px(2.)).child(name(label, cx)).child(hint(about, cx));
    div().flex().items_center().gap(tokens(cx).u(4.)).child(words).child(control)
}

/// A knob as a bar, its value in the bubble.
fn slider(
    label: &'static str,
    about: &'static str,
    value: f32,
    bounds: (f32, f32),
    decimals: usize,
    set: impl Fn(&mut Knobs, f32) + 'static,
    cx: &App,
) -> Div {
    let bar = Slider::new(label, label, value, bounds, move |value, _, cx| tweak(cx, |knobs| set(knobs, value)))
        .look(SliderLook::Bar)
        .label(move |value| format!("{value:.decimals$}"))
        .w(px(BAR));
    row(label, about, bar, cx)
}
