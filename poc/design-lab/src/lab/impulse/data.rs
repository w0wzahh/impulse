//! The sample library and trainer: what Impulse would read from its sources.

use crate::lab::icons::Icon;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Support {
    Ready,
    UpdatePending,
    NoTrainer,
}

pub struct Game {
    pub name: &'static str,
    pub store: &'static str,
    pub support: Support,
    pub favorite: bool,
    pub version: &'static str,
    pub hours: f32,
    pub sessions: u32,
}

const fn game(name: &'static str, store: &'static str, support: Support, favorite: bool, version: &'static str) -> Game {
    Game { name, store, support, favorite, version, hours: 12.4, sessions: 8 }
}

pub const GAMES: [Game; 9] = [
    game("Cyberpunk 2077", "Steam", Support::Ready, true, "2.21"),
    game("Elden Ring", "Steam", Support::Ready, true, "1.16"),
    game("Baldur's Gate 3", "GOG", Support::Ready, false, "4.1"),
    game("Hades II", "Epic", Support::Ready, false, "0.9"),
    game("Starfield", "Steam", Support::UpdatePending, false, "1.14"),
    game("Hollow Knight", "Steam", Support::NoTrainer, false, "1.5"),
    game("Monster Hunter Wilds", "Steam", Support::Ready, false, "1.02"),
    game("Red Dead Redemption 2", "Epic", Support::Ready, false, "1.31"),
    game("Stardew Valley", "GOG", Support::Ready, false, "1.6"),
];

pub enum Kind {
    Toggle,
    /// Ten ticks across `min..=max`.
    Slider {
        min: f64,
        max: f64,
    },
    /// Typed or nudged by `step`; `set`: kept only on SET.
    Number {
        min: f64,
        max: f64,
        step: f64,
        set: bool,
    },
    Button,
    Selection(&'static [&'static str]),
}

pub struct Cheat {
    pub name: &'static str,
    pub category: &'static str,
    pub kind: Kind,
    /// A cap per hotkey slot, as printed.
    pub keys: &'static [&'static str],
    pub tip: Option<&'static str>,
    /// The value it starts at, which is off.
    pub default: f64,
}

const fn cheat(name: &'static str, category: &'static str, kind: Kind, keys: &'static [&'static str], default: f64) -> Cheat {
    Cheat { name, category, kind, keys, tip: None, default }
}

pub const CHEATS: [Cheat; 11] = [
    Cheat { tip: Some("Health stays full; falls still hurt."), ..cheat("Infinite Health", "Player", Kind::Toggle, &["F1"], 0.) },
    cheat("Infinite Stamina", "Player", Kind::Toggle, &["F2"], 0.),
    cheat("Damage Multiplier", "Player", Kind::Slider { min: 1., max: 10. }, &["↓ CTRL+F3", "↑ F3"], 1.),
    cheat("Super Jump", "Player", Kind::Toggle, &["F4"], 0.),
    cheat("Set Money", "Inventory", Kind::Number { min: 0., max: 999_999., step: 1000., set: true }, &["CTRL+F5"], 25_000.),
    cheat("Item Quantity", "Inventory", Kind::Number { min: 1., max: 99., step: 1., set: false }, &["↓ CTRL+F6", "↑ F6"], 10.),
    cheat("Refill Ammo", "Inventory", Kind::Button, &["F7"], 0.),
    cheat("No Reload", "Inventory", Kind::Toggle, &["F8"], 0.),
    cheat("Game Speed", "World", Kind::Slider { min: 0.1, max: 3. }, &["↓ CTRL+F9", "↑ F9"], 1.),
    cheat("Time of Day", "World", Kind::Selection(&["Morning", "Noon", "Evening", "Night"]), &["← CTRL+F10", "→ F10"], 1.),
    cheat("Freeze Enemies", "World", Kind::Toggle, &["F11"], 0.),
];

/// Pinned at start: they open the list.
pub const PINNED: [usize; 2] = [0, 4];

/// A collection's name, glyph and mods, toggles only.
pub const COLLECTIONS: [(&str, Icon, &[usize]); 2] = [("Boss fight", Icon::Swords, &[0, 1, 10]), ("Explore", Icon::Crosshair, &[3, 7])];
