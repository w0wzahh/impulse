//! Knobs in, every color, shadow and size out: `theme.css` as one pure function, run on a change, never per frame.

use std::sync::Arc;

use gpui_kit::{BackdropFilter, Background, BoxShadow, Hsla, Pixels, SharedString, px, solid_background};

use super::{
    color::{BLACK, Oklch, WHITE},
    knobs::{CONTRAST, FROST, GROUND, Knobs, LENS, LIFT, Mode, Stage, Surface, VEIL},
    style::{Character, Type},
};

/// A color role of a control: its fill, the fill on hover, the text on the fill, the text on the page, a wash, an outline.
#[derive(Clone, Copy, Debug)]
pub struct Tone {
    pub base: Hsla,
    pub hover: Hsla,
    pub fg: Hsla,
    pub ink: Hsla,
    pub soft: Hsla,
    pub soft_hover: Hsla,
    pub edge: Hsla,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Accent,
    Neutral,
    Success,
    Warning,
    Danger,
    Info,
}

/// Every fill is a face (`Material`, by `surface`) or one of these washes over whatever is beneath, so it reads the same
/// on any face; only a control's own mark (a solid fill, a thumb, a tick) is opaque.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub accent: Tone,
    pub neutral: Tone,
    pub success: Tone,
    pub warning: Tone,
    pub danger: Tone,
    pub info: Tone,
    /// The page under a control over art: media's one exception, opaque enough for its caption.
    pub scrim: Hsla,
    pub text_1: Hsla,
    pub text_2: Hsla,
    pub text_3: Hsla,
    /// Disabled text, separators.
    pub text_4: Hsla,
    pub stroke_1: Hsla,
    pub stroke_2: Hsla,
    pub stroke_3: Hsla,
    pub hover: Hsla,
    /// A selected row.
    pub selected: Hsla,
    /// A switch's or slider's knob.
    pub thumb: Hsla,
}

impl Palette {
    pub fn tone(&self, role: Role) -> Tone {
        match role {
            Role::Accent => self.accent,
            Role::Neutral => self.neutral,
            Role::Success => self.success,
            Role::Warning => self.warning,
            Role::Danger => self.danger,
            Role::Info => self.info,
        }
    }
}

/// A surface as drawn, resolved once: `panel` and `pop` only apply it.
#[derive(Clone, Debug)]
pub struct Face {
    pub fill: Background,
    pub stroke: Hsla,
    pub shadows: Vec<BoxShadow>,
    pub backdrop: Option<BackdropFilter>,
}

#[derive(Clone, Debug)]
pub struct Material {
    pub panel: Face,
    pub pop: Face,
    /// The window's chrome: a panel's fill and backdrop, without its liquid edge or shadow, so bars and panels are one
    /// material.
    pub bar: Face,
}

#[derive(Clone, Debug)]
pub struct Elevation {
    pub pop: BoxShadow,
    pub thumb: BoxShadow,
}

/// A soft ellipse of color on the stage; positions and radii are fractions of the window.
#[derive(Clone, Copy, Debug)]
pub struct Blob {
    pub at: (f32, f32),
    pub radii: (f32, f32),
    pub color: Hsla,
}

#[derive(Clone, Copy, Debug)]
pub enum Pattern {
    Dots { step: f32, color: Hsla },
    Grid { step: f32, color: Hsla },
}

#[derive(Clone, Debug)]
pub struct StageLook {
    pub base: Hsla,
    pub pattern: Option<Pattern>,
    pub blobs: Vec<Blob>,
}

#[derive(Clone, Copy, Debug)]
pub enum Radius {
    Sm,
    Base,
    Lg,
    Xl,
    Full,
}

#[derive(Clone, Debug)]
pub struct Tokens {
    pub knobs: Knobs,
    pub character: Character,
    pub color: Palette,
    pub material: Material,
    pub elevation: Elevation,
    /// Shared: the stage's paint closure holds it without a copy per frame.
    pub stage: Arc<StageLook>,
}

impl Tokens {
    pub fn font(&self) -> &SharedString {
        &self.knobs.font
    }

    pub fn mono(&self) -> &SharedString {
        &self.knobs.mono
    }

    pub fn family(&self, face: Type) -> &SharedString {
        if face.mono { self.mono() } else { self.font() }
    }

    /// `n` density units: paddings and gaps.
    pub fn u(&self, n: f32) -> Pixels {
        px(n * self.knobs.density.unit())
    }

    /// A text step named by its size at the style's body.
    pub fn text(&self, step: f32) -> Pixels {
        px(step / self.character.body * self.knobs.text)
    }

    pub fn radius(&self, step: Radius) -> Pixels {
        let k = match step {
            Radius::Sm => 0.4,
            Radius::Base => 0.5,
            Radius::Lg => 0.75,
            Radius::Xl => 1.,
            Radius::Full if self.character.pills => return px(9999.),
            Radius::Full => 1.,
        };
        px(self.knobs.radius * k)
    }
}

pub fn resolve(knobs: Knobs) -> Tokens {
    let dark = knobs.mode == Mode::Dark;
    // Opaque: a fill and the ink on it are picked as a pair.
    let accent = Oklch { a: 1., ..knobs.accent };
    let tint = knobs.tint.clamp(0., 1.) * if dark { (accent.c * 0.25).min(0.035) } else { (accent.c * 0.06).min(0.008) };
    let tinted = |l: f32| Oklch::new(l, tint, accent.h);
    // White on dark, black on light: the overlays that lift or sink a layer, as strong as the contrast asks.
    let over = if dark { WHITE } else { BLACK };
    let k = knobs.contrast.clamp(CONTRAST.0, CONTRAST.1);
    let ink = |alpha| wash(over, alpha, k);
    let text_1 = if dark {
        Oklch::new((0.97 - (1. - k) * 0.35).min(1.), 0.004, 260.)
    } else {
        Oklch::new((0.22 + (1. - k) * 0.35).max(0.), 0.005, 260.)
    };
    // Every layer is a step off the page, so `ground` moves them all.
    let page = (if dark { 0.155 } else { 0.978 } + knobs.ground.clamp(GROUND.0, GROUND.1) * if dark { 1. } else { -1. }).clamp(0., 1.);
    // White stays white: no tint survives at full lightness.
    let step = |delta: f32| match (page + delta).clamp(0., 1.) {
        1. => WHITE,
        l => tinted(l),
    };
    // A panel's and a pop's rise off the page; only panels follow `lift`.
    let rise = if dark { 0.05 } else { 0.022 };
    let lift = knobs.lift.clamp(LIFT.0, LIFT.1);
    let bg_base = step(0.);

    let mut color = Palette {
        accent: Tone {
            base: accent.into(),
            hover: accent.mix(if dark { WHITE } else { BLACK }, 0.1).into(),
            fg: accent.ink().into(),
            // Readable on the page whatever the knob's lightness.
            ink: accent.with_l(if dark { accent.l.max(0.65) } else { accent.l.min(0.52) }).into(),
            soft: wash(accent, if dark { 0.2 } else { 0.14 }, k),
            soft_hover: wash(accent, 0.26, k),
            edge: wash(accent, 0.4, k),
        },
        neutral: Tone {
            base: text_1.into(),
            hover: text_1.alpha(0.88).into(),
            fg: bg_base.into(),
            ink: text_1.into(),
            soft: ink(if dark { 0.09 } else { 0.05 }),
            soft_hover: ink(if dark { 0.12 } else { 0.08 }),
            edge: ink(if dark { 0.15 } else { 0.14 }),
        },
        success: status(if dark { Oklch::new(0.74, 0.16, 152.) } else { Oklch::new(0.6, 0.17, 152.) }, 0.16, k),
        warning: status(if dark { Oklch::new(0.82, 0.16, 75.) } else { Oklch::new(0.72, 0.16, 70.) }, 0.14, k),
        danger: status(if dark { Oklch::new(0.68, 0.2, 25.) } else { Oklch::new(0.56, 0.22, 25.) }, 0.16, k),
        info: status(if dark { Oklch::new(0.74, 0.14, 235.) } else { Oklch::new(0.58, 0.19, 250.) }, 0.16, k),
        scrim: bg_base.alpha(0.75).into(),
        text_1: text_1.into(),
        text_2: ink(if dark { 0.72 } else { 0.66 }),
        text_3: ink(if dark { 0.5 } else { 0.54 }),
        text_4: ink(if dark { 0.3 } else { 0.32 }),
        stroke_1: ink(0.08),
        stroke_2: ink(if dark { 0.15 } else { 0.14 }),
        stroke_3: ink(0.22),
        hover: ink(if dark { 0.07 } else { 0.045 }),
        selected: ink(if dark { 0.1 } else { 0.07 }),
        thumb: WHITE.into(),
    };
    // Depth: light panels lift off the page instead of resting on a hairline; glass floats.
    let contact = shadow(0., 1., 2., 0., 0.04);
    let resting = if dark { vec![] } else { vec![contact.clone(), shadow(0., 6., 16., -6., 0.08)] };
    // A translucent face is its tone (`lift`) over the frosted stage, as much as `veil` asks; glass also bends its edge,
    // whose glint is the outline. A pop has its own veil and frost.
    let (tone, pop_tone) = (step(lift * rise), step(rise));
    let (veil, pop_veil) = (knobs.veil.clamp(VEIL.0, VEIL.1), knobs.pop_veil.clamp(VEIL.0, VEIL.1));
    let frost = |frost: f32| frost.clamp(FROST.0, FROST.1);
    let behind = |blur: f32| match knobs.surface {
        Surface::Flat => None,
        Surface::Subtle => (blur > 0.).then(|| BackdropFilter { blur: px(blur), ..Default::default() }),
        Surface::Glass => Some(BackdropFilter {
            blur: px(blur),
            saturation: 1.5,
            refraction: px(knobs.lens.clamp(LENS.0, LENS.1)),
            rim: if dark { 0.3 } else { 0.6 },
        }),
    };
    let (backdrop, pop_backdrop) = (behind(frost(knobs.frost)), behind(frost(knobs.pop_frost)));
    let (surf, surf_pop): (Hsla, Hsla) = match knobs.surface {
        Surface::Flat => (tone.into(), pop_tone.into()),
        _ => (tone.alpha(veil).into(), pop_tone.alpha(pop_veil).into()),
    };
    let panel_shadows = match (knobs.surface, dark) {
        (Surface::Glass, true) => vec![shadow(0., 8., 24., -8., 0.4)],
        (Surface::Glass, false) => vec![contact, shadow(0., 12., 32., -12., 0.16)],
        _ => resting,
    };
    if knobs.surface == Surface::Glass {
        color.stroke_1 = ink(0.06);
    }
    let elevation = Elevation { pop: shadow(0., 16., 40., -12., 0.45), thumb: shadow(0., 1., 2., 0., 0.2) };
    let chrome = backdrop.map(|filter| BackdropFilter { refraction: px(0.), rim: 0., ..filter });
    // The fill covers glass's glint as much as the veil does; the outline shows as much.
    let outline = |stroke: Hsla, veil| if knobs.surface == Surface::Glass { stroke.opacity(veil) } else { stroke };
    let material = Material {
        panel: face(surf, outline(color.stroke_1, veil), backdrop, panel_shadows),
        pop: face(surf_pop, outline(color.stroke_2, pop_veil), pop_backdrop, vec![elevation.pop.clone()]),
        bar: face(surf, color.stroke_1, chrome, vec![]),
    };
    let stage = Arc::new(stage(knobs.stage, accent, text_1, bg_base, dark, k));
    let character = Character::of(knobs.style);
    Tokens { knobs, character, color, material, elevation, stage }
}

fn face(fill: Hsla, stroke: Hsla, backdrop: Option<BackdropFilter>, shadows: Vec<BoxShadow>) -> Face {
    Face { fill: solid_background(fill), stroke, shadows, backdrop }
}

fn status(base: Oklch, soft: f32, contrast: f32) -> Tone {
    Tone {
        base: base.into(),
        hover: base.with_l(base.l + 0.04).into(),
        fg: base.ink().into(),
        ink: base.into(),
        soft: wash(base, soft, contrast),
        soft_hover: wash(base, 0.26, contrast),
        edge: wash(base, 0.4, contrast),
    }
}

/// A translucent `color` as strong as the contrast asks.
fn wash(color: Oklch, alpha: f32, contrast: f32) -> Hsla {
    color.alpha((alpha * contrast).min(1.)).into()
}

fn shadow(x: f32, y: f32, blur: f32, spread: f32, alpha: f32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), BLACK.alpha(alpha).into()).blur_radius(px(blur)).spread_radius(px(spread))
}

fn stage(stage: Stage, accent: Oklch, text_1: Oklch, base: Oklch, dark: bool, contrast: f32) -> StageLook {
    let blob = |at, radii, strength: f32| Blob { at, radii, color: accent.alpha(strength).into() };
    let dots = Pattern::Dots { step: 22., color: wash(text_1, 0.08, contrast) };
    let (pattern, blobs) = match stage {
        Stage::Plain => (None, vec![]),
        Stage::Clean => (Some(dots), vec![blob((0.5, 0.), (0.8, 0.6), 0.1)]),
        Stage::Noisy => (
            Some(dots),
            vec![blob((0.2, 0.1), (0.6, 0.5), 0.28), blob((0.85, 0.8), (0.55, 0.45), 0.22), blob((0.6, 0.5), (0.4, 0.4), 0.12)],
        ),
        Stage::Grid => (
            Some(Pattern::Grid { step: 32., color: wash(text_1, if dark { 0.05 } else { 0.06 }, contrast) }),
            vec![blob((0.5, 0.), (0.8, 0.6), 0.08)],
        ),
    };
    StageLook { base: base.into(), pattern, blobs }
}

#[cfg(test)]
mod tests {
    use gpui_kit::Rgba;

    use super::*;
    use crate::design::knobs::{Density, Style};

    fn luma(color: Hsla) -> f32 {
        let Rgba { r, g, b, .. } = color.into();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    #[test]
    fn text_contrasts_with_the_page_in_both_modes() {
        for mode in [Mode::Dark, Mode::Light] {
            let tokens = resolve(Knobs { mode, ..Knobs::default() });
            assert!((luma(tokens.color.text_1) - luma(tokens.stage.base)).abs() > 0.6, "{mode:?}");
        }
    }

    #[test]
    fn without_tint_the_backgrounds_are_grey() {
        let Rgba { r, g, b, .. } = resolve(Knobs { tint: 0., ..Knobs::default() }).stage.base.into();
        assert!((r - g).abs() < 1e-3 && (g - b).abs() < 1e-3);
    }

    #[test]
    fn text_on_the_accent_takes_the_higher_contrast() {
        let fg = |hex| luma(resolve(Knobs { accent: Oklch::from_hex(hex), ..Knobs::default() }).color.accent.fg);
        assert!(fg(0xC6FF3D) < 0.01, "black on lime");
        assert!(fg(0x3B3FA0) > 0.99, "white on indigo");
    }

    #[test]
    fn only_glass_has_a_liquid_edge() {
        for surface in [Surface::Flat, Surface::Subtle, Surface::Glass] {
            let panel = resolve(Knobs { surface, ..Knobs::default() }).material.panel;
            assert_eq!(panel.backdrop.is_some_and(|filter| filter.rim > 0.), surface == Surface::Glass);
        }
    }

    #[test]
    fn washes_show_the_face_beneath() {
        for surface in [Surface::Flat, Surface::Subtle, Surface::Glass] {
            for mode in [Mode::Dark, Mode::Light] {
                let c = resolve(Knobs { surface, mode, ..Knobs::default() }).color;
                for wash in [c.hover, c.selected, c.neutral.soft, c.accent.soft, c.stroke_1] {
                    assert!(wash.a < 1., "{surface:?} {mode:?}");
                }
            }
        }
    }

    #[test]
    fn bars_and_panels_are_one_material() {
        for surface in [Surface::Flat, Surface::Subtle, Surface::Glass] {
            let Material { panel, bar, .. } = resolve(Knobs { surface, ..Knobs::default() }).material;
            assert_eq!(bar.backdrop.map(|filter| filter.blur), panel.backdrop.map(|filter| filter.blur), "{surface:?}");
        }
    }

    #[test]
    fn veil_and_frost_shape_a_translucent_face() {
        let panel = |veil, frost| resolve(Knobs { surface: Surface::Glass, veil, frost, ..Knobs::default() }).material.panel;
        let (thin, thick) = (panel(0.2, 2.), panel(0.8, 20.));
        assert!(thin.fill.as_solid().unwrap().a < thick.fill.as_solid().unwrap().a);
        assert!(thin.backdrop.unwrap().blur < thick.backdrop.unwrap().blur);
        let flat = resolve(Knobs { veil: 0.2, ..Knobs::default() }).material.panel;
        assert_eq!(flat.fill.as_solid().unwrap().a, 1.);
        let pop = |veil, pop_veil| {
            let pop = resolve(Knobs { surface: Surface::Glass, veil, pop_veil, ..Knobs::default() }).material.pop;
            pop.fill.as_solid().unwrap().a
        };
        assert_eq!(pop(0.1, 0.9), pop(0.9, 0.9), "a pop's veil is its own");
    }

    #[test]
    fn sizes_follow_their_knobs() {
        let tokens = resolve(Knobs { density: Density::Spacious, radius: 20., text: 18., ..Knobs::default() });
        assert_eq!(tokens.u(4.), px(20.));
        assert_eq!(tokens.radius(Radius::Base), px(10.));
        assert_eq!(tokens.text(15.), px(18.));
    }

    #[test]
    fn contrast_moves_text_off_the_page() {
        for mode in [Mode::Dark, Mode::Light] {
            let gap = |contrast| {
                let tokens = resolve(Knobs { mode, contrast, ..Knobs::default() });
                (luma(tokens.color.text_1) - luma(tokens.stage.base)).abs()
            };
            assert!(gap(0.7) < gap(1.) && gap(1.) < gap(1.3), "{mode:?}");
        }
    }

    #[test]
    fn ground_moves_the_page_and_lift_the_panels() {
        let tokens = |ground, lift| resolve(Knobs { ground, lift, surface: Surface::Flat, ..Knobs::default() });
        let (base, darker, flat) = (tokens(0., 1.), tokens(-0.05, 1.), tokens(0., 0.));
        assert!(luma(darker.stage.base) < luma(base.stage.base));
        let panel = |tokens: &Tokens| tokens.material.panel.fill.as_solid().unwrap();
        assert!(luma(panel(&darker)) < luma(panel(&base)));
        assert!((luma(panel(&flat)) - luma(flat.stage.base)).abs() < 1e-4);
    }

    #[test]
    fn a_style_names_its_text_steps_at_its_own_body() {
        let hud = resolve(Knobs { style: Style::Hud, text: 14., ..Knobs::default() });
        assert_eq!(hud.text(10.5), px(10.5));
        assert_eq!(resolve(Knobs::default()).text(15.), px(15.));
    }

    #[test]
    fn a_hud_has_no_pills() {
        let radius = |style| resolve(Knobs { style, radius: 4., ..Knobs::default() }).radius(Radius::Full);
        assert_eq!(radius(Style::Hud), px(4.));
        assert!(radius(Style::Soft) > px(999.));
    }
}
