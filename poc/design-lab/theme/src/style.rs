//! The widgets' character: `style` resolved to the text roles, control sizes and shapes each widget reads.

use crate::knobs::Style;

/// A text role; every text a widget or a screen draws is one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Text {
    /// The micro-label over a value or a group.
    Eyebrow,
    /// Counts, versions, notes, the status bar.
    Meta,
    /// Badges, options, chips, keys.
    Tag,
    /// What a field holds: typed text, a placeholder, a search.
    Field,
    Hint,
    Body,
    /// What a row leads with: a game's or a mod's name.
    Name,
    /// A button's caption; its size follows the button's.
    Label,
    /// A section's title.
    Heading,
    Title,
    /// A page's hero title.
    Display,
    /// A big number: a stat, a clock.
    Figure,
}

/// A text role as drawn; `size` is named at the style's body. No GPUI types: the theme crate will own it.
#[derive(Clone, Copy, Debug)]
pub struct Type {
    pub size: f32,
    pub weight: f32,
    pub mono: bool,
    pub caps: bool,
    /// ems between letters.
    pub tracking: f32,
}

/// A control size's height and caption, px at the style's body.
#[derive(Clone, Copy, Debug)]
pub struct Control {
    pub height: f32,
    pub text: f32,
}

/// A face per text role.
#[derive(Clone, Copy, Debug)]
pub struct Types {
    pub eyebrow: Type,
    pub meta: Type,
    pub tag: Type,
    pub field: Type,
    pub hint: Type,
    pub body: Type,
    pub name: Type,
    pub label: Type,
    pub heading: Type,
    pub title: Type,
    pub display: Type,
    pub figure: Type,
}

#[derive(Clone, Copy, Debug)]
pub struct Character {
    /// px of the body every text step is named at.
    pub body: f32,
    pub types: Types,
    /// By `Size`: small, medium, large.
    pub controls: [Control; 3],
    /// px of a segmented control and of an off-on pair.
    pub compact: f32,
    /// The current option filled with the accent, not washed in it; a switch is an off-on pair.
    pub solid_pick: bool,
    /// Badges are pills, else they take the radius.
    pub pills: bool,
    /// A stepped slider is a row of ticks.
    pub ticks: bool,
    /// A featured panel has accent corners.
    pub brackets: bool,
    /// A tour outlines its target, unless a tour or a step says otherwise.
    pub tour_ring: bool,
}

const fn face(size: f32, weight: f32, mono: bool, caps: bool, tracking: f32) -> Type {
    Type { size, weight, mono, caps, tracking }
}

const fn control(height: f32, text: f32) -> Control {
    Control { height, text }
}

/// The web's, at a 15 px body.
const SOFT: Character = Character {
    body: 15.,
    types: Types {
        eyebrow: face(11., 600., false, true, 0.14),
        meta: face(12.5, 400., false, false, 0.),
        tag: face(12., 500., false, false, 0.),
        field: face(14., 400., false, false, 0.),
        hint: face(12.5, 400., false, false, 0.),
        body: face(15., 400., false, false, 0.),
        name: face(13.5, 500., false, false, 0.),
        label: face(13., 500., false, false, 0.),
        heading: face(15., 600., false, false, -0.01),
        title: face(20., 650., false, false, -0.01),
        display: face(40., 700., false, false, -0.02),
        figure: face(28., 650., false, false, -0.01),
    },
    controls: [control(32., 13.), control(34., 13.), control(36., 13.5)],
    compact: 34.,
    solid_pick: false,
    pills: true,
    ticks: false,
    brackets: false,
    tour_ring: true,
};

/// Impulse's, at a 14 px body: names in capitals, metadata in mono.
const HUD: Character = Character {
    body: 14.,
    types: Types {
        eyebrow: face(10.5, 500., true, true, 0.),
        meta: face(11., 500., true, true, 0.),
        tag: face(10.5, 700., true, true, 0.),
        field: face(12.5, 400., true, false, 0.),
        hint: face(13., 400., false, false, 0.),
        body: face(14., 400., false, false, 0.),
        name: face(14., 600., false, true, 0.),
        label: face(12.5, 700., false, true, 0.14),
        heading: face(13., 700., false, true, 0.16),
        title: face(20., 700., false, true, 0.1),
        display: face(56., 700., false, true, 0.04),
        figure: face(42., 700., true, false, 0.),
    },
    controls: [control(26., 11.), control(30., 12.), control(38., 12.5)],
    compact: 24.,
    solid_pick: true,
    pills: false,
    ticks: true,
    brackets: true,
    tour_ring: true,
};

impl Character {
    pub fn of(style: Style) -> Self {
        match style {
            Style::Soft => SOFT,
            Style::Hud => HUD,
        }
    }

    pub fn of_text(&self, role: Text) -> Type {
        let t = &self.types;
        match role {
            Text::Eyebrow => t.eyebrow,
            Text::Meta => t.meta,
            Text::Tag => t.tag,
            Text::Field => t.field,
            Text::Hint => t.hint,
            Text::Body => t.body,
            Text::Name => t.name,
            Text::Label => t.label,
            Text::Heading => t.heading,
            Text::Title => t.title,
            Text::Display => t.display,
            Text::Figure => t.figure,
        }
    }
}
