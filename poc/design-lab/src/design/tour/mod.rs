//! Tours as data: steps over the app's own controls, which one runner per window plays.

mod runner;
#[cfg(test)]
mod tests;

pub use runner::{Guide, Says, TourEvent, Tours};

pub use super::widgets::Anchor;

/// What the app knows: a step whose fact holds is skipped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fact(pub &'static str);

/// What the app reports: a step waiting for it is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Signal(pub &'static str);

/// Where the app takes the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Route(pub &'static str);

pub struct Tour {
    pub id: &'static str,
    pub start: Route,
    pub steps: &'static [Step],
}

#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub id: &'static str,
    does: Does,
    side: Side,
    skip_if: Option<Fact>,
    at: Option<Route>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Does {
    /// Read, then Next.
    Show(Anchor),
    /// The user presses the target; the rest of the window is blocked.
    Press(Anchor),
    /// The user acts elsewhere: a banner, no block.
    Wait(Signal),
}

/// The tip's side of its target, flipped if it does not fit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Top,
    Right,
    Bottom,
    Left,
}

impl Step {
    pub const fn show(id: &'static str, anchor: Anchor) -> Self {
        Self::new(id, Does::Show(anchor))
    }

    pub const fn press(id: &'static str, anchor: Anchor) -> Self {
        Self::new(id, Does::Press(anchor))
    }

    pub const fn wait(id: &'static str, signal: Signal) -> Self {
        Self::new(id, Does::Wait(signal))
    }

    /// Skipped while `fact` holds: its state is already there.
    pub const fn skip_if(self, fact: Fact) -> Self {
        Self { skip_if: Some(fact), ..self }
    }

    /// Goes to `route` first; without it the user is expected there.
    pub const fn at(self, route: Route) -> Self {
        Self { at: Some(route), ..self }
    }

    pub const fn side(self, side: Side) -> Self {
        Self { side, ..self }
    }

    const fn new(id: &'static str, does: Does) -> Self {
        Self { id, does, side: Side::Bottom, skip_if: None, at: None }
    }
}
