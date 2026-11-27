//! The gallery as the tour sees it: nothing is a fact, a route is the Tour story, the texts.

use gpui_kit::{App, SharedString, WeakEntity, Window};

use tweak_ui::tour::{Fact, Guide, Route, Says};

use crate::{app::Gallery, stories::STORIES, tours};

pub(crate) struct GalleryGuide(pub WeakEntity<Gallery>);

impl Guide for GalleryGuide {
    fn holds(&self, _: Fact, _: &App) -> bool {
        false
    }

    fn go(&self, _: Route, window: &mut Window, cx: &mut App) {
        let story = STORIES.iter().position(|story| story.slug() == "tour/tour").expect("the Tour story is registered");
        self.0.update(cx, |gallery, cx| gallery.select(story, window, cx)).ok();
    }

    fn says(&self, text: Says, _: &App) -> SharedString {
        match text {
            Says::Title(tour) => tours::text(tour, "title"),
            Says::Step(tour, step) => tours::text(tour, step),
            Says::Next => "Next",
            Says::Done => "Done",
            Says::Back => "Back",
            Says::Skip => "Skip step",
            Says::Exit => "End tour",
            Says::Missing => "It is not on screen: skip this step or end the tour.",
        }
        .into()
    }
}
