//! Controls that take a value: switches, picks, sliders, text.

mod choice;
mod input;
mod slider;

pub use choice::{segmented, swatch, switch};
pub use input::input;
pub use slider::Slider;
