//! The lab's glyphs, Impulse's own svgs, and the assets GPUI loads them from.

use std::borrow::Cow;

use gpui_kit::{AssetSource, Hsla, Result, SharedString, Svg, assets::Assets as KitAssets};

use crate::design::widgets::icon;

macro_rules! icons {
    ($($name:ident = $file:literal),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Icon { $($name),* }

        impl Icon {
            fn path(self) -> &'static str {
                match self { $(Self::$name => concat!("icons/", $file, ".svg")),* }
            }
        }

        fn bundled(path: &str) -> Option<&'static [u8]> {
            $(if path == concat!("icons/", $file, ".svg") {
                return Some(include_bytes!(concat!("../../../../crates/shell/assets/icons/", $file, ".svg")));
            })*
            None
        }
    };
}

icons! {
    Settings = "settings",
    Phone = "phone",
    Close = "close",
    WinMin = "win-min",
    WinMax = "win-max",
    Pin = "pin",
    Star = "star",
    StarFill = "star-fill",
    ChevronDown = "chevron-down",
    ChevronRight = "chevron-right",
    Info = "info",
    Expand = "expand",
    Play = "play",
    Check = "check",
    Folder = "folder",
    External = "external",
    More = "more",
    Plus = "plus",
    Layers = "layers",
    Warn = "warn",
    Swords = "swords",
    Crosshair = "crosshair",
    Github = "github",
    Discord = "discord",
    Bug = "bug",
    Coffee = "coffee",
}

impl Icon {
    pub fn svg(self, size: f32, color: impl Into<Hsla>) -> Svg {
        icon(self.path(), size, color)
    }
}

/// The lab's icons, then gpui-kit's for its stock components.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match bundled(path) {
            Some(bytes) => Ok(Some(Cow::Borrowed(bytes))),
            None => KitAssets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        KitAssets.list(path)
    }
}
