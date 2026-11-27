//! The gallery's own glyphs: gpui-kit's stock set, which `main` loads as the app's assets.

use gpui_kit::{Hsla, Svg};
use tweak_ui::widgets::icon;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Close,
    ChevronDown,
}

impl Icon {
    pub fn svg(self, size: f32, color: impl Into<Hsla>) -> Svg {
        icon(
            match self {
                Self::Close => "icons/close.svg",
                Self::ChevronDown => "icons/chevron-down.svg",
            },
            size,
            color,
        )
    }
}
