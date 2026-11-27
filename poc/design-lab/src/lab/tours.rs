//! The lab's tours and the names they use: a use case each, and the onboarding.

use tweak_theme::{Choices, Stage};

use crate::design::tour::{Anchor, Fact, Look, Route, Side, Signal, Step, Tour};

pub mod anchor {
    use super::Anchor;

    pub const TWEAKS: Anchor = Anchor::new("tweaks");
    pub const GAMES: Anchor = Anchor::new("games");
    pub const LAUNCH: Anchor = Anchor::new("launch");
    pub const MODS: Anchor = Anchor::new("mods");
    pub const STAGE: Anchor = Anchor::new("stage");
    pub const MEDIA: Anchor = Anchor::new("media");
    pub const DIM: Anchor = Anchor::new("dim");
}

pub mod fact {
    use super::Fact;

    pub const TWEAKS_OPEN: Fact = Fact("tweaks-open");
    pub const RUNNING: Fact = Fact("running");
}

pub mod signal {
    use super::Signal;

    /// A file chosen for the stage.
    pub const MEDIA: Signal = Signal("media");
}

pub mod route {
    use super::Route;

    /// Impulse's window, the tweaks closed.
    pub const LIBRARY: Route = Route("library");
    pub const TWEAKS: Route = Route("tweaks");
}

pub static STAGE_IMAGE: Tour = Tour {
    id: "stage-image",
    start: route::LIBRARY,
    look: Look::NONE,
    steps: &[
        Step::press("open", anchor::TWEAKS).skip_if(fact::TWEAKS_OPEN).next(),
        Step::press("stage", anchor::STAGE).side(Side::Left).next(),
        Step::press("image", anchor::STAGE.item(option(Stage::Image))).side(Side::Left).next(),
        Step::press("file", anchor::MEDIA).side(Side::Left),
        Step::wait("pick", signal::MEDIA),
        Step::show("dim", anchor::DIM).side(Side::Left),
    ],
};

pub static LAUNCH: Tour = Tour {
    id: "launch",
    start: route::LIBRARY,
    look: Look::NONE,
    steps: &[
        Step::press("pick", anchor::GAMES).side(Side::Right).next(),
        Step::press("launch", anchor::LAUNCH).skip_if(fact::RUNNING),
        Step::show("mods", anchor::MODS).side(Side::Top),
    ],
};

pub static WELCOME: Tour = Tour {
    id: "welcome",
    start: route::LIBRARY,
    // The onboarding only dims, bar the small gear; the list is big, so its hole is wider.
    look: Look::NONE.ring(false),
    steps: &[
        Step::show("library", anchor::GAMES).side(Side::Right).look(Look::NONE.pad(3.)),
        Step::show("launch", anchor::LAUNCH),
        Step::show("tweaks", anchor::TWEAKS).look(Look::NONE.ring(true)),
        Step::show("look", anchor::STAGE).side(Side::Left).at(route::TWEAKS),
    ],
};

/// The help section's use cases, then the onboarding.
pub static TOURS: [&Tour; 3] = [&STAGE_IMAGE, &LAUNCH, &WELCOME];

/// A stage's place in its menu, which lists `Stage::ALL`.
const fn option(stage: Stage) -> usize {
    let mut at = 0;
    while Stage::ALL[at] as usize != stage as usize {
        at += 1;
    }
    at
}

/// `tour-{id}-{key}` in English: a step's text, or `title`.
pub fn text(tour: &str, key: &str) -> &'static str {
    let texts = TEXTS.iter().find(|&&(id, _)| id == tour).map_or(&[][..], |&(_, texts)| texts);
    texts.iter().find(|&&(at, _)| at == key).map_or("", |&(_, text)| text)
}

const TEXTS: &[(&str, &[(&str, &str)])] = &[
    (
        "stage-image",
        &[
            ("title", "Put a picture behind the app"),
            ("open", "The gear in the title bar opens the tweaks."),
            ("stage", "The stage is what lies behind the panels. Open its menu."),
            ("image", "Pick Image."),
            ("file", "Choose the picture on your disk."),
            ("pick", "Pick a picture in the dialog."),
            ("dim", "Dim lays the page's color over the picture, so the text stays readable."),
        ],
    ),
    (
        "launch",
        &[
            ("title", "Start a game with mods"),
            ("pick", "Pick the game to play."),
            ("launch", "Launch starts the game and attaches its trainer."),
            ("mods", "With the game running, its mods unlock here."),
        ],
    ),
    (
        "welcome",
        &[
            ("title", "A tour of Impulse"),
            ("library", "Your library: every game found on this PC."),
            ("launch", "Launch a game here; its mods attach by themselves."),
            ("tweaks", "The gear opens the tweaks: the look of the whole app."),
            ("look", "The stage behind the panels: a color, a pattern, a picture or a video."),
        ],
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tour_and_step_has_an_english_text() {
        for tour in TOURS {
            for key in std::iter::once("title").chain(tour.steps.iter().map(|step| step.id)) {
                assert!(!text(tour.id, key).is_empty(), "tour-{}-{key}", tour.id);
            }
        }
    }
}
