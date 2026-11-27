//! The gallery window: the stage behind a tree of stories, the open story on the canvas, the knobs docked at its right.

use std::fs;

use crate::{
    guide::GalleryGuide,
    impulse::ImpulseScreen,
    stories::{IMPULSE, STORIES},
    tours, tweaks, video,
};
use gpui_kit::{
    AnyView, App, AppContext, Context, Entity, FocusHandle, IntoElement, KeyBinding, Render, StyleRefinement, Window, actions, div,
    prelude::*, px,
};
use tweak_ui::{
    Part, Role, Stage, Text, look, part, tokens,
    tour::{TourEvent, Tours},
    widgets::{Press, Size, Variant, button, hint, navigable, styled, title},
};

actions!(gallery, [ToggleTweaks]);

pub fn bind_keys(cx: &mut App) {
    tweak_ui::widgets::bind_keys(cx);
    cx.bind_keys([KeyBinding::new("cmd-,", ToggleTweaks, Some("Gallery"))]);
}

/// `theme.json` in the working directory, `LAB_KNOBS` over it for the run.
pub fn open_look(cx: &mut App) {
    const FILE: &str = "theme.json";
    let session = std::env::var("LAB_KNOBS").ok();
    look::open(cx, fs::read_to_string(FILE).ok().as_deref(), session.as_deref(), |json, _| drop(fs::write(FILE, json)));
}

pub struct Gallery {
    /// The open story, and each one's view once made: its state lives while another is open.
    pub(crate) story: usize,
    views: Vec<Option<AnyView>>,
    /// The knobs are docked, and their stage menu is open.
    pub(crate) tweaks: bool,
    pub(crate) stage_menu: bool,
    focus: FocusHandle,
    stage: Entity<Stage>,
    /// Over everything, pops included.
    pub(crate) tours: Entity<Tours>,
    /// The tours done: the catalog marks them.
    pub(crate) finished: Vec<&'static str>,
    /// The dock drawn apart: a video frame redraws the root, not it.
    tweaks_part: Entity<Part>,
}

impl Gallery {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let stage = cx.new(|cx| Stage::new(video::player(), window, cx));
        let guide = GalleryGuide(cx.weak_entity());
        let tours = cx.new(|cx| Tours::new(guide, window, cx));
        cx.subscribe(&tours, |gallery, _, event: &TourEvent, cx| {
            if let TourEvent::Finished(id) = *event {
                gallery.finished.push(id);
                cx.notify();
            }
        })
        .detach();
        // Keys reach the gallery's actions only through a focused element, so a control closed under focus hands it back.
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        cx.on_focus_lost(window, |gallery, window, cx| gallery.focus.focus(window, cx)).detach();
        if let Some(tour) = std::env::var("LAB_TOUR").ok().and_then(|id| tours::TOURS.into_iter().find(|tour| tour.id == id)) {
            tours.update(cx, |tours, cx| tours.start(tour, cx));
        }
        let tweaks_part = part(cx, |gallery, _, cx| gallery.tweaks_dock(cx).into_any_element());
        let mut gallery = Self {
            story: IMPULSE,
            views: vec![None; STORIES.len()],
            tweaks: std::env::var("LAB_TWEAKS").ok().is_none_or(|open| open != "0"),
            stage_menu: false,
            focus,
            stage,
            tours,
            finished: Vec::new(),
            tweaks_part,
        };
        // `STORY=form/checkbox` opens that story.
        let first = std::env::var("STORY").ok().and_then(|slug| STORIES.iter().position(|story| story.slug() == slug));
        gallery.select(first.unwrap_or(IMPULSE), window, cx);
        gallery
    }

    /// Opens story `at`, making its view the first time.
    pub(crate) fn select(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.views[at].is_none() {
            self.views[at] = Some((STORIES[at].make)(window, cx));
        }
        self.story = at;
        cx.notify();
    }

    /// The Impulse story's screen, once it has been opened.
    pub(crate) fn impulse(&self) -> Option<Entity<ImpulseScreen>> {
        self.views[IMPULSE].clone()?.downcast().ok()
    }

    /// Opens or closes the dock, its stage menu closed.
    pub(crate) fn show_tweaks(&mut self, open: bool, cx: &mut Context<Self>) {
        (self.tweaks, self.stage_menu) = (open, false);
        if let Some(impulse) = self.impulse().filter(|_| open) {
            impulse.update(cx, |screen, cx| screen.close_menu(cx));
        }
        cx.notify();
    }

    /// The story's name and the dock's switch, over the canvas.
    fn heading(&self, cx: &Context<Self>) -> impl IntoElement {
        let (t, story) = (tokens(cx), &STORIES[self.story]);
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .h(px(52.))
            .px(t.u(6.))
            .child(div().flex().items_baseline().gap(t.u(2.5)).child(title(story.name, cx)).child(hint(story.group, cx)))
            .child(
                button("tweaks-switch", if self.tweaks { "Hide tweaks" } else { "Tweaks" }, Variant::Ghost, Role::Neutral, Size::Md, cx)
                    .on_press(cx.listener(|gallery, _, _, cx| gallery.show_tweaks(!gallery.tweaks, cx))),
            )
    }

    fn canvas(&self, cx: &Context<Self>) -> impl IntoElement {
        let (t, story) = (tokens(cx), &STORIES[self.story]);
        let view = self.views[self.story].clone().expect("the open story has a view");
        let canvas = div().flex_1().min_w_0().h_full().flex().flex_col();
        match story.fill {
            // A whole screen has no heading: its own title bar carries the gear.
            true => canvas.child(div().flex_1().min_h_0().flex().child(view)),
            false => canvas
                .child(self.heading(cx))
                .child(div().id("canvas").flex_1().min_h_0().overflow_y_scroll().px(t.u(6.)).pb(t.u(8.)).child(view)),
        }
    }
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let dock = StyleRefinement::default().w(px(tweaks::WIDTH)).h_full().flex_none();
        navigable(styled(div(), Text::Body, t))
            .track_focus(&self.focus)
            .key_context("Gallery")
            .on_action(cx.listener(|gallery, _: &ToggleTweaks, _, cx| gallery.show_tweaks(!gallery.tweaks, cx)))
            .size_full()
            .relative()
            .text_color(t.color.text_2)
            .child(self.stage.clone().cached(StyleRefinement::default().absolute().top_0().left_0().size_full()))
            .child(
                div()
                    .absolute()
                    .size_full()
                    .flex()
                    .child(self.sidebar(cx))
                    .child(self.canvas(cx))
                    .when(self.tweaks, |root| root.child(self.tweaks_part.clone().cached(dock))),
            )
            .child(Tours::layer(&self.tours))
    }
}

/// Saves the window's frame once it has settled, then quits; `LAB_KEYS="tab tab right"` types those keys first.
#[cfg(feature = "shot")]
pub fn shoot(window: gpui_kit::AnyWindowHandle, path: std::path::PathBuf, cx: &mut App) {
    // `Keystroke::parse` takes a static: a shot runs once.
    let keys: Vec<_> = std::env::var("LAB_KEYS")
        .unwrap_or_default()
        .leak()
        .split_whitespace()
        .filter_map(|key| gpui_kit::Keystroke::parse(key).ok())
        .collect();
    cx.spawn(async move |cx| {
        use std::time::Duration;
        // Keys need the first frame's tab stops; a first run after a build compiles its shaders.
        cx.background_executor().timer(Duration::from_millis(if keys.is_empty() { 700 } else { 2000 })).await;
        for key in keys {
            // Tab walks the last frame's stops, and the shot takes the last frame drawn: frames between. Enter and Space
            // press on the key's release.
            let _ = window.update(cx, |_, window, cx| {
                window.dispatch_keystroke(key.clone(), cx);
                window.dispatch_event(gpui_kit::PlatformInput::KeyUp(gpui_kit::KeyUpEvent { keystroke: key }), cx);
            });
            cx.background_executor().timer(Duration::from_millis(300)).await;
        }
        let shot = window.update(cx, |_, window, _| window.render_to_image());
        match shot {
            Ok(Ok(image)) => {
                if let Err(error) = image.save(&path) {
                    eprintln!("no shot at {}: {error}", path.display());
                }
            }
            other => eprintln!("no shot: {:?}", other.map(|result| result.err())),
        }
        cx.update(|cx| cx.quit());
    })
    .detach();
}
