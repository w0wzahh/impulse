//! A lab for the design engine: a sample screen and the knobs that restyle it live.
//!
//! `LAB_KNOBS='{"surface":"glass"}'` starts with those knobs over the saved ones; with the `shot` feature,
//! `LAB_SHOT=out.png` saves the first frames to a PNG and quits; `LAB_TWEAKS=1` (the popup open),
//! `LAB_LIVE=1` (a run on), `LAB_ART=hero.jpg` and `LAB_WALL=wall.jpg` (a picture under everything) set up a shot.

mod design;
mod lab;

use std::borrow::Cow;

use gpui_kit::{App, AppContext, Bounds, WindowBounds, WindowOptions, px, size};

fn main() {
    gpui_kit::application().with_assets(lab::icons::Assets).run(|cx: &mut App| {
        gpui_kit::init(cx);
        load_fonts(cx);
        lab::bind_keys(cx);
        let file = lab::ThemeFile::beside_cwd();
        design::set(cx, file.load());
        cx.set_global(file);
        let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        let (window, _) = gpui_kit::open_window(options, cx, |window, cx| cx.new(|cx| lab::Lab::new(window, cx))).expect("window opens");
        #[cfg(feature = "shot")]
        if let Some(path) = std::env::var_os("LAB_SHOT") {
            lab::shoot(window, path.into(), cx);
        }
        #[cfg(not(feature = "shot"))]
        let _ = window;
        cx.activate(true);
    });
}

/// Impulse's faces, for its preset; the system's are there anyway.
fn load_fonts(cx: &mut App) {
    macro_rules! face {
        ($file:literal) => {
            Cow::Borrowed(include_bytes!(concat!("../../../crates/shell/assets/fonts/", $file, ".ttf")).as_slice())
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
