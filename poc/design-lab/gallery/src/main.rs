//! The gallery of the kit's controls: a tree of stories, the open one on a canvas, and the knobs that restyle it live.
//!
//! `LAB_KNOBS='{"surface":"glass"}'` lays those keys over `theme.json` for the run; with the `shot` feature,
//! `LAB_SHOT=out.png` saves the first frames to a PNG and quits; `STORY=form/checkbox` (that story open), `LAB_TWEAKS=0`
//! (the dock closed), `LAB_TOUR=1` (the Tour story's tour started) and `LAB_KEYS="tab tab"` (keys typed first) set up a shot.

mod app;
mod faces;
mod guide;
mod icons;
mod sidebar;
mod stories;
mod tours;
mod tweaks;
mod video;

use std::borrow::Cow;

use gpui_kit::{App, AppContext, Bounds, WindowBounds, WindowOptions, px, size};

fn main() {
    gpui_kit::application().with_assets(gpui_kit::assets::Assets).run(|cx: &mut App| {
        gpui_kit::init(cx);
        load_fonts(cx);
        app::bind_keys(cx);
        app::open_look(cx);
        let bounds = Bounds::centered(None, size(px(1600.), px(860.)), cx);
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        let (window, _) =
            gpui_kit::open_window(options, cx, |window, cx| cx.new(|cx| app::Gallery::new(window, cx))).expect("window opens");
        #[cfg(feature = "shot")]
        if let Some(path) = std::env::var_os("LAB_SHOT") {
            app::shoot(window, path.into(), cx);
        }
        #[cfg(not(feature = "shot"))]
        let _ = window;
        cx.activate(true);
    });
}

/// The faces the `impulse` preset names; the system's are there anyway.
fn load_fonts(cx: &mut App) {
    macro_rules! face {
        ($file:literal) => {
            Cow::Borrowed(include_bytes!(concat!("../assets/fonts/", $file, ".ttf")).as_slice())
        };
    }
    let faces = vec![
        face!("ChakraPetch-Regular"),
        face!("ChakraPetch-Medium"),
        face!("ChakraPetch-SemiBold"),
        face!("ChakraPetch-Bold"),
        face!("JetBrainsMono-Regular"),
        face!("JetBrainsMono-Medium"),
        face!("JetBrainsMono-Bold"),
    ];
    cx.text_system().add_fonts(faces).expect("bundled fonts load");
}
