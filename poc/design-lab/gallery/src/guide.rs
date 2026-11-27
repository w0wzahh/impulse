//! The lab as the tours see it: what holds, where a route goes, the texts.

use gpui_kit::{App, SharedString, WeakEntity, Window};

use tweak_ui::tour::{Fact, Guide, Route, Says};

use crate::{
    app::Gallery,
    stories::IMPULSE,
    tours::{self, fact, route},
};

pub(super) struct GalleryGuide(pub WeakEntity<Gallery>);

impl Guide for GalleryGuide {
    fn holds(&self, fact: Fact, cx: &App) -> bool {
        self.0.upgrade().is_some_and(|gallery| {
            let gallery = gallery.read(cx);
            match fact {
                fact::TWEAKS_OPEN => gallery.tweaks,
                fact::RUNNING => gallery.impulse().is_some_and(|screen| screen.read(cx).running()),
                _ => false,
            }
        })
    }

    fn go(&self, route: Route, window: &mut Window, cx: &mut App) {
        self.0
            .update(cx, |gallery, cx| {
                gallery.select(IMPULSE, window, cx);
                gallery.show_tweaks(route == route::TWEAKS, cx);
            })
            .ok();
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
