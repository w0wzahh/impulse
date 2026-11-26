//! The control at the right of a mod's row, one per kind.

use gpui_kit::{AnyElement, Context, Div, IntoElement, Stateful, div, prelude::*, px};

use super::{
    ImpulseScreen,
    data::{CHEATS, Kind},
    number,
};
use crate::{
    design::{
        Role, Text, tokens,
        widgets::{MenuEvent, Size, Slider, Variant, button, dropdown, frame, input, switch, text},
    },
    lab::icons::Icon,
};

impl ImpulseScreen {
    pub(super) fn control(&self, index: usize, cx: &Context<Self>) -> AnyElement {
        let t = tokens(cx);
        let c = t.color;
        let (value, live) = (self.values[index], self.is_live(index));
        let value_color = if live { c.accent.ink } else { c.text_3 };
        match CHEATS[index].kind {
            Kind::Toggle => switch(("toggle", index), live, cx)
                .on_click(cx.listener(move |screen, _, _, cx| {
                    let on = screen.values[index] != 0.;
                    screen.set(index, if on { 0. } else { 1. }, cx);
                }))
                .into_any_element(),
            Kind::Slider { min, max } => {
                let this = cx.weak_entity();
                let slider = Slider::new(("slider", index), value as f32, (min as f32, max as f32), move |value, _, cx| {
                    this.update(cx, |screen, cx| screen.set(index, f64::from(value), cx)).ok();
                })
                .steps(10)
                .muted(!live)
                .disabled(!self.running());
                div()
                    .flex()
                    .items_center()
                    .gap(t.u(1.25))
                    // Ticks size themselves; a track takes this width.
                    .child(div().w(px(90.)).flex().child(slider))
                    .child(text(Text::Field, number(value), cx).w(px(38.)).flex().justify_end().text_color(value_color))
                    .into_any_element()
            }
            Kind::Number { set: true, .. } => div()
                .flex()
                .gap(t.u(2.))
                .child(self.field(index, cx))
                .child(self.press(index, "Set", cx).on_click(cx.listener(move |screen, _, window, cx| {
                    let typed = screen.fields[index].as_ref().and_then(|field| field.read(cx).value().trim().parse().ok());
                    if let Some(value) = typed {
                        screen.set(index, value, cx);
                    }
                    screen.show_field(index, window, cx);
                    screen.flash(index, cx);
                })))
                .into_any_element(),
            Kind::Number { step, .. } => {
                let nudge = |id: &'static str, label: &'static str, by: f64| {
                    button((id, index), label, Variant::Outline, Role::Neutral, Size::Sm, cx).w(px(26.)).px_0().on_click(cx.listener(
                        move |screen, _, window, cx| {
                            screen.set(index, screen.values[index] + by, cx);
                            screen.show_field(index, window, cx);
                        },
                    ))
                };
                div()
                    .flex()
                    .gap(t.u(2.))
                    .child(nudge("decrease", "−", -step))
                    .child(self.field(index, cx).text_color(value_color))
                    .child(nudge("increase", "+", step))
                    .into_any_element()
            }
            Kind::Button => self
                .press(index, "Execute", cx)
                .px(t.u(3.5))
                .on_click(cx.listener(move |screen, _, _, cx| screen.flash(index, cx)))
                .into_any_element(),
            Kind::Selection(options) => {
                let current = value as usize;
                let trigger = frame(cx)
                    .id(("select", index))
                    .w(px(112.))
                    .h(px(26.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(t.u(1.5))
                    .pl(t.u(2.5))
                    .pr(t.u(2.))
                    .cursor_pointer()
                    .text_color(c.text_2)
                    .child(text(Text::Tag, options[current], cx).min_w_0().truncate())
                    .child(Icon::ChevronDown.svg(11., c.text_3));
                if !self.running() {
                    return trigger.into_any_element();
                }
                let this = cx.weak_entity();
                dropdown(
                    trigger,
                    self.menu == Some(index),
                    options,
                    current,
                    px(112.),
                    move |event, _, cx| {
                        this.update(cx, |screen, cx| {
                            if let MenuEvent::Pick(option) = event {
                                screen.set(index, option as f64, cx);
                            }
                            screen.menu = match event {
                                MenuEvent::Open(true) => Some(index),
                                _ => None,
                            };
                            cx.notify();
                        })
                        .ok();
                    },
                    cx,
                )
                .into_any_element()
            }
        }
    }

    /// A button with no state of its own: it confirms a press for a moment, at the same width.
    fn press(&self, index: usize, label: &'static str, cx: &Context<Self>) -> Stateful<Div> {
        let (label, role) = if self.flashed == Some(index) { ("Done", Role::Accent) } else { (label, Role::Neutral) };
        button(("press", index), label, Variant::Outline, role, Size::Sm, cx).min_w(px(64.))
    }

    fn field(&self, index: usize, cx: &Context<Self>) -> Div {
        let field = self.fields[index].as_ref().expect("a number cheat has a field");
        frame(cx)
            .w(px(72.))
            .h(px(26.))
            .flex()
            .items_center()
            .px(tokens(cx).u(2.))
            .child(input(field, Text::Field, cx).disabled(!self.running()))
    }
}
