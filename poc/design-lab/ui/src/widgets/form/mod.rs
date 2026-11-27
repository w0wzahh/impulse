//! Controls that take a value: switches, picks, sliders, text.

mod checkbox;
mod choice;
mod input;
mod number;
mod radio;
mod slider;
#[cfg(test)]
mod tests;

pub use checkbox::{Check, checkbox};
pub use choice::{segmented, swatch, switch};
pub use input::input;
pub use number::number_input;
pub use radio::{RadioGroup, radio_group};
pub use slider::Slider;
