//! The stories: samples of a kit control on the canvas, each a small view with its own state, in the kit's folders.

mod button;
mod checkbox;

use gpui_kit::{AnyView, App, Div, Render, Window, div, prelude::*};
use tweak_ui::{tokens, widgets::eyebrow};

/// A page of the sidebar's tree. A `fill` story is a whole screen: it takes the canvas and its own heading.
pub struct Story {
    pub group: &'static str,
    pub name: &'static str,
    pub fill: bool,
    pub make: fn(&mut Window, &mut App) -> AnyView,
}

impl Story {
    /// `group/name`, lowercase: what `STORY` names.
    pub fn slug(&self) -> String {
        format!("{}/{}", self.group, self.name).to_lowercase()
    }
}

const fn story(group: &'static str, name: &'static str, make: fn(&mut Window, &mut App) -> AnyView) -> Story {
    Story { group, name, fill: false, make }
}

/// Where the Impulse screen is: the tours and the first story.
pub const IMPULSE: usize = 0;

/// In the sidebar's order: a group's stories together.
pub static STORIES: &[Story] = &[
    Story { group: "Screens", name: "Impulse", fill: true, make: crate::impulse::make },
    story("Button", "Button", button::make),
    story("Form", "Checkbox", checkbox::make),
];

/// A story's view from its state's constructor.
fn view<V: Render>(cx: &mut App, build: impl FnOnce(&mut gpui_kit::Context<V>) -> V) -> AnyView {
    cx.new(build).into()
}

/// The story's sections, one under another.
fn page(cx: &App) -> Div {
    div().flex().flex_col().gap(tokens(cx).u(8.))
}

/// A named section: its samples go under the title.
fn section(title: &'static str, cx: &App) -> Div {
    div().flex().flex_col().gap(tokens(cx).u(3.)).child(eyebrow(title, cx))
}

/// Samples side by side.
fn row(cx: &App) -> Div {
    div().flex().flex_wrap().items_center().gap(tokens(cx).u(3.))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_registry_names_every_story_once_with_a_group_together_and_impulse_first() {
        let slugs: Vec<_> = STORIES.iter().map(Story::slug).collect();
        let mut seen = slugs.clone();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), slugs.len());
        assert_eq!(STORIES[IMPULSE].slug(), "screens/impulse");
        let groups: Vec<_> = STORIES.iter().map(|story| story.group).collect();
        assert!(
            groups.chunk_by(|a, b| a == b).count() == groups.iter().collect::<std::collections::HashSet<_>>().len(),
            "a group is one run"
        );
    }
}
