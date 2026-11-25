//! Knobs in, every color, shadow and size out: `theme.css` as one pure function, run on a change, never per frame.

use std::sync::Arc;

use gpui_kit::{BackdropFilter, Background, BoxShadow, Hsla, Pixels, linear_color_stop, linear_gradient, px, solid_background};

use super::{
    color::{BLACK, Oklch, WHITE, over},
    knobs::{Knobs, Mode, Stage, Surface},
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

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub accent: Tone,
    pub neutral: Tone,
    pub success: Tone,
    pub warning: Tone,
    pub danger: Tone,
    pub info: Tone,
    pub surf: Hsla,
    pub surf_hi: Hsla,
    pub surf_pop: Hsla,
    pub text_1: Hsla,
    pub text_2: Hsla,
    pub text_3: Hsla,
    pub stroke_1: Hsla,
    pub stroke_2: Hsla,
    pub stroke_3: Hsla,
    pub hover: Hsla,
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
}

/// Glass's extras over a plain face: a sheen from the top left, an edge lit from there (its first and last stops) and,
/// on panels, a shadow.
struct Glass {
    sheen: Hsla,
    edge: (Hsla, Hsla),
    pop_edge: (Hsla, Hsla),
    shadow: BoxShadow,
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
    pub color: Palette,
    pub material: Material,
    pub elevation: Elevation,
    /// Shared: the stage's paint closure holds it without a copy per frame.
    pub stage: Arc<StageLook>,
}

impl Tokens {
    /// `n` density units: paddings and gaps.
    pub fn u(&self, n: f32) -> Pixels {
        px(n * self.knobs.density.unit())
    }

    /// A text step named by its size at the default 15 px body.
    pub fn text(&self, step: f32) -> Pixels {
        px(step / 15. * self.knobs.font)
    }

    pub fn radius(&self, step: Radius) -> Pixels {
        let k = match step {
            Radius::Sm => 0.4,
            Radius::Base => 0.5,
            Radius::Lg => 0.75,
            Radius::Xl => 1.,
            Radius::Full => return px(9999.),
        };
        px(self.knobs.radius * k)
    }
}

pub fn resolve(knobs: Knobs) -> Tokens {
    let dark = knobs.mode == Mode::Dark;
    let accent = knobs.accent;
    let tint = match (knobs.tint, dark) {
        (false, _) => 0.,
        (true, true) => (accent.c * 0.25).min(0.035),
        (true, false) => (accent.c * 0.06).min(0.008),
    };
    let tinted = |l: f32| Oklch::new(l, tint, accent.h);
    // White on dark, black on light: the overlays that lift or sink a layer.
    let over = if dark { WHITE } else { BLACK };
    let text_1 = if dark { Oklch::new(0.97, 0.004, 260.) } else { Oklch::new(0.22, 0.005, 260.) };
    let bg_base = tinted(if dark { 0.155 } else { 0.978 });

    let mut color = Palette {
        accent: Tone {
            base: accent.into(),
            hover: accent.mix(if dark { WHITE } else { BLACK }, 0.1).into(),
            fg: accent.ink().into(),
            ink: if dark { accent } else { accent.with_l(accent.l.min(0.52)) }.into(),
            soft: accent.alpha(if dark { 0.2 } else { 0.14 }).into(),
            soft_hover: accent.alpha(0.26).into(),
            edge: accent.alpha(0.4).into(),
        },
        neutral: Tone {
            base: text_1.into(),
            hover: text_1.alpha(0.88).into(),
            fg: bg_base.into(),
            ink: text_1.into(),
            soft: tinted(if dark { 0.245 } else { 0.955 }).into(),
            soft_hover: over.alpha(if dark { 0.12 } else { 0.08 }).into(),
            edge: over.alpha(if dark { 0.15 } else { 0.14 }).into(),
        },
        success: status(if dark { Oklch::new(0.74, 0.16, 152.) } else { Oklch::new(0.6, 0.17, 152.) }, 0.16),
        warning: status(if dark { Oklch::new(0.82, 0.16, 75.) } else { Oklch::new(0.72, 0.16, 70.) }, 0.14),
        danger: status(if dark { Oklch::new(0.68, 0.2, 25.) } else { Oklch::new(0.56, 0.22, 25.) }, 0.16),
        info: status(if dark { Oklch::new(0.74, 0.14, 235.) } else { Oklch::new(0.58, 0.19, 250.) }, 0.16),
        surf: if dark { tinted(0.205) } else { WHITE }.into(),
        surf_hi: tinted(if dark { 0.245 } else { 0.955 }).into(),
        surf_pop: if dark { tinted(0.205) } else { WHITE }.into(),
        text_1: text_1.into(),
        text_2: over.alpha(if dark { 0.72 } else { 0.66 }).into(),
        text_3: over.alpha(if dark { 0.5 } else { 0.54 }).into(),
        stroke_1: over.alpha(0.08).into(),
        stroke_2: over.alpha(if dark { 0.15 } else { 0.14 }).into(),
        stroke_3: over.alpha(0.22).into(),
        hover: over.alpha(if dark { 0.07 } else { 0.045 }).into(),
        thumb: WHITE.into(),
    };
    let mut glass = None;
    match (knobs.surface, dark) {
        (Surface::Flat, _) => {}
        (Surface::Subtle, true) => {
            color.surf = WHITE.alpha(0.035).into();
            color.surf_hi = WHITE.alpha(0.065).into();
            color.surf_pop = WHITE.alpha(0.).into();
        }
        (Surface::Subtle, false) => {
            color.surf = BLACK.alpha(0.022).into();
            color.surf_hi = BLACK.alpha(0.045).into();
        }
        (Surface::Glass, true) => {
            color.surf = WHITE.alpha(0.06).into();
            color.surf_hi = WHITE.alpha(0.1).into();
            color.stroke_1 = WHITE.alpha(0.1).into();
            color.surf_pop = tinted(0.2).alpha(0.7).into();
            glass = Some(Glass {
                sheen: WHITE.alpha(0.07).into(),
                edge: (WHITE.alpha(0.13).into(), WHITE.alpha(0.08).into()),
                pop_edge: (WHITE.alpha(0.22).into(), WHITE.alpha(0.12).into()),
                shadow: shadow(0., 12., 32., -12., 0.55),
            });
        }
        (Surface::Glass, false) => {
            color.surf = WHITE.alpha(0.55).into();
            color.surf_hi = WHITE.alpha(0.75).into();
            color.stroke_1 = BLACK.alpha(0.07).into();
            color.surf_pop = WHITE.alpha(0.8).into();
            glass = Some(Glass {
                sheen: WHITE.alpha(0.45).into(),
                edge: (WHITE.alpha(0.7).into(), BLACK.alpha(0.05).into()),
                pop_edge: (WHITE.into(), BLACK.alpha(0.1).into()),
                shadow: shadow(0., 12., 32., -12., 0.16),
            });
        }
    }
    let (backdrop, pop_backdrop) = match knobs.surface {
        Surface::Flat => (None, None),
        // A light subtle pop is opaque.
        Surface::Subtle => (filter(6., 1.), if dark { filter(24., 1.) } else { None }),
        Surface::Glass => (filter(28., 1.6), filter(32., 1.8)),
    };
    let elevation = Elevation { pop: shadow(0., 16., 40., -12., 0.45), thumb: shadow(0., 1., 2., 0., 0.2) };
    let sheen = glass.as_ref().map(|glass| glass.sheen);
    let (edge, pop_edge) = (glass.as_ref().map(|glass| glass.edge), glass.as_ref().map(|glass| glass.pop_edge));
    let material = Material {
        panel: face(color.surf, color.stroke_1, backdrop, sheen, edge, glass.map(|glass| glass.shadow)),
        pop: face(color.surf_pop, color.stroke_2, pop_backdrop, sheen, pop_edge, Some(elevation.pop.clone())),
    };
    let stage = Arc::new(stage(knobs.stage, accent, text_1, bg_base, dark));
    Tokens { knobs, color, material, elevation, stage }
}

fn face(
    fill: Hsla,
    stroke: Hsla,
    backdrop: Option<BackdropFilter>,
    sheen: Option<Hsla>,
    edge: Option<(Hsla, Hsla)>,
    shadow: Option<BoxShadow>,
) -> Face {
    // GPUI has no gradient border: the lit edge is an inset band on the top and left, the border takes the shade.
    let (stroke, lit) = match edge {
        Some((lit, shade)) => (shade, Some(BoxShadow::new(px(1.), px(1.), lit).inset())),
        None => (stroke, None),
    };
    // One background per element: the sheen is folded into the fill as its first stop.
    let fill = match sheen {
        Some(sheen) => linear_gradient(135., linear_color_stop(over(sheen, fill), 0.), linear_color_stop(fill, 0.45)),
        None => solid_background(fill),
    };
    Face { fill, stroke, shadows: shadow.into_iter().chain(lit).collect(), backdrop }
}

fn filter(blur: f32, saturation: f32) -> Option<BackdropFilter> {
    Some(BackdropFilter { blur: px(blur), saturation })
}

fn status(base: Oklch, soft: f32) -> Tone {
    Tone {
        base: base.into(),
        hover: base.with_l(base.l + 0.04).into(),
        fg: base.ink().into(),
        ink: base.into(),
        soft: base.alpha(soft).into(),
        soft_hover: base.alpha(0.26).into(),
        edge: base.alpha(0.4).into(),
    }
}

fn shadow(x: f32, y: f32, blur: f32, spread: f32, alpha: f32) -> BoxShadow {
    BoxShadow::new(px(x), px(y), BLACK.alpha(alpha).into()).blur_radius(px(blur)).spread_radius(px(spread))
}

fn stage(stage: Stage, accent: Oklch, text_1: Oklch, base: Oklch, dark: bool) -> StageLook {
    let k = if dark { 1. } else { 0.6 };
    let blob = |at, radii, strength: f32| Blob { at, radii, color: accent.alpha(strength * k).into() };
    let dots = Pattern::Dots { step: 22., color: text_1.alpha(0.08).into() };
    let (pattern, blobs) = match stage {
        Stage::Plain => (None, vec![]),
        Stage::Clean => (Some(dots), vec![blob((0.5, 0.), (0.8, 0.6), 0.1)]),
        Stage::Noisy => (
            Some(dots),
            vec![blob((0.2, 0.1), (0.6, 0.5), 0.28), blob((0.85, 0.8), (0.55, 0.45), 0.22), blob((0.6, 0.5), (0.4, 0.4), 0.12)],
        ),
        Stage::Grid => (
            Some(Pattern::Grid { step: 32., color: text_1.alpha(if dark { 0.05 } else { 0.06 }).into() }),
            vec![blob((0.5, 0.), (0.8, 0.6), 0.08)],
        ),
    };
    StageLook { base: base.into(), pattern, blobs }
}

#[cfg(test)]
mod tests {
    use gpui_kit::Rgba;

    use super::*;
    use crate::design::knobs::Density;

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
        let Rgba { r, g, b, .. } = resolve(Knobs { tint: false, ..Knobs::default() }).stage.base.into();
        assert!((r - g).abs() < 1e-3 && (g - b).abs() < 1e-3);
    }

    #[test]
    fn text_on_the_accent_takes_the_higher_contrast() {
        let fg = |hex| luma(resolve(Knobs { accent: Oklch::from_hex(hex), ..Knobs::default() }).color.accent.fg);
        assert!(fg(0xC6FF3D) < 0.01, "black on lime");
        assert!(fg(0x3B3FA0) > 0.99, "white on indigo");
    }

    #[test]
    fn only_glass_lights_a_panel_edge() {
        for surface in [Surface::Flat, Surface::Subtle, Surface::Glass] {
            let panel = resolve(Knobs { surface, ..Knobs::default() }).material.panel;
            assert_eq!(panel.shadows.iter().any(|shadow| shadow.inset), surface == Surface::Glass);
        }
    }

    #[test]
    fn sizes_follow_their_knobs() {
        let tokens = resolve(Knobs { density: Density::Spacious, radius: 20., font: 18., ..Knobs::default() });
        assert_eq!(tokens.u(4.), px(20.));
        assert_eq!(tokens.radius(Radius::Base), px(10.));
        assert_eq!(tokens.text(15.), px(18.));
    }
}
