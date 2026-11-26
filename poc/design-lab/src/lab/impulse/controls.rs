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
        widgets::{Dropdown, MenuEvent, Press, Size, Slider, Variant, button, frame, input, switch, text},
    },
    lab::icons::Icon,
};

impl ImpulseScreen {
    pub(super) fn control(&self, index: usize, cx: &Context<Self>) -> AnyElement {
        let t = tokens(cx);
        let c = t.color;
        let (value, live, running) = (self.values[index], self.is_live(index), self.running());
        let value_color = if live { c.accent.ink } else { c.text_3 };
        match CHEATS[index].kind {
            // Idle, a control shows its value but is no tab stop: the trainer would not take it.
            Kind::Toggle => switch(("toggle", index), CHEATS[index].name, live, cx)
                .when(running, |toggle| {
                    toggle.on_press(cx.listener(move |screen, _, _, cx| {
                        let on = screen.values[index] != 0.;
                        screen.set(index, if on { 0. } else { 1. }, cx);
                    }))
                })
                .into_any_element(),
            Kind::Slider { min, max } => {
                let this = cx.weak_entity();
                let slider =
                    Slider::new(("slider", index), CHEATS[index].name, value as f32, (min as f32, max as f32), move |value, _, cx| {
                        this.update(cx, |screen, cx| screen.set(index, f64::from(value), cx)).ok();
                    })
                    .steps(10)
                    .muted(!live)
                    .disabled(!running);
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
                .child(self.press(index, "Set", cx).when(running, |set| {
                    set.on_press(cx.listener(move |screen, _, window, cx| {
                        let typed = screen.fields[index].as_ref().and_then(|field| field.read(cx).value().trim().parse().ok());
                        if let Some(value) = typed {
                            screen.set(index, value, cx);
                        }
                        screen.show_field(index, window, cx);
                        screen.flash(index, cx);
                    }))
                }))
                .into_any_element(),
            Kind::Number { step, .. } => {
                let nudge = |id: &'static str, label: &'static str, by: f64| {
                    button((id, index), label, Variant::Outline, Role::Neutral, Size::Sm, cx).w(px(26.)).px_0().when(running, |nudge| {
                        nudge.on_press(cx.listener(move |screen, _, window, cx| {
                            screen.set(index, screen.values[index] + by, cx);
                            screen.show_field(index, window, cx);
                        }))
                    })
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
                .when(running, |execute| execute.on_press(cx.listener(move |screen, _, _, cx| screen.flash(index, cx))))
                .into_any_element(),
            Kind::Selection(options) => {
                let current = value as usize;
                let trigger = |value| {
                    frame(cx)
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
                        .child(text(Text::Tag, value, cx).min_w_0().truncate())
                        .child(Icon::ChevronDown.svg(11., c.text_3))
                };
                let this = cx.weak_entity();
                Dropdown::new(trigger, CHEATS[index].name, options.iter().copied(), current, move |event, _, cx| {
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
                })
                .open(self.menu == Some(index))
                .width(px(112.))
                .disabled(!running)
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
