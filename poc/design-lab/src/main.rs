//! A lab for the design engine: a sample screen and the knobs that restyle it live.
//!
//! `LAB_KNOBS='{"surface":"glass"}'` starts with those knobs over the saved ones; with the `shot` feature,
//! `LAB_SHOT=out.png` saves the first frames to a PNG and quits.

mod design;
mod lab;

use gpui_kit::{App, AppContext, Bounds, WindowBounds, WindowOptions, px, size};

fn main() {
    gpui_kit::application().run(|cx: &mut App| {
        gpui_kit::init(cx);
        let file = lab::ThemeFile::beside_cwd();
        design::set(cx, file.load());
        cx.set_global(file);
        let bounds = Bounds::centered(None, size(px(1360.), px(860.)), cx);
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        let (window, _) = gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| lab::Lab::default())).expect("window opens");
        #[cfg(feature = "shot")]
        if let Some(path) = std::env::var_os("LAB_SHOT") {
            lab::shoot(window, path.into(), cx);
        }
        #[cfg(not(feature = "shot"))]
        let _ = window;
        cx.activate(true);
    });
}
