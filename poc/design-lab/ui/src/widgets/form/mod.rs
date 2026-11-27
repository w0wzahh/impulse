//! Controls that take a value: switches, picks, sliders, text.

mod checkbox;
mod choice;
mod input;
mod slider;
#[cfg(test)]
mod tests;

pub use checkbox::{Check, checkbox};
pub use choice::{segmented, swatch, switch};
pub use input::input;
pub use slider::Slider;
