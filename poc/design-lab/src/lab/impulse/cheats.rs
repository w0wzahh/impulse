//! The mods: collections, a filter with the save switch and RESET, then pinned first and the trainer's categories,
//! each foldable.

use gpui_kit::{AnyElement, Context, Div, FontWeight, IntoElement, Role as Aria, SharedString, Toggled, div, prelude::*, px};

use super::{
    ImpulseScreen,
    data::{CHEATS, COLLECTIONS, GAMES, Support},
};
use crate::{
    design::{
        Radius, Role, Text, tokens,
        widgets::{Press, Size, Variant, button, control, icon_button, input, keycap, panel, switch, text},
    },
    lab::icons::Icon,
};

const PINNED: &str = "Pinned";
/// The control column's width: the widest control, so rows line up.
const CONTROL_WIDTH: f32 = 150.;

impl ImpulseScreen {
    pub(super) fn cheats(&self, cx: &Context<Self>) -> AnyElement {
        let t = tokens(cx);
        let c = t.color;
        let game = &GAMES[self.open];
        if game.support == Support::NoTrainer {
            return notice("No trainer", format!("No trainer for {}", game.name).into(), "Another store's release may have one.", cx)
                .into_any_element();
        }
        let query = self.cheat_filter.read(cx).value().to_lowercase();
        // Pinned first, then the categories in the trainer's order; numbers stay through the filter and folds.
        let mut sections: Vec<(&'static str, Vec<usize>)> = vec![(PINNED, (0..CHEATS.len()).filter(|&at| self.pinned[at]).collect())];
        for (at, cheat) in CHEATS.iter().enumerate().filter(|&(at, _)| !self.pinned[at]) {
            match sections.iter_mut().find(|(title, _)| *title == cheat.category) {
                Some((_, rows)) => rows.push(at),
                None => sections.push((cheat.category, vec![at])),
            }
        }
        let (mut rows, mut number, mut shown) = (Vec::new(), 0, 0);
        for (title, cheats) in sections {
            let cheats: Vec<_> = cheats
                .into_iter()
                .map(|at| {
                    number += 1;
                    (at, number)
                })
                .filter(|&(at, _)| query.is_empty() || CHEATS[at].name.to_lowercase().contains(&query))
                .collect();
            if cheats.is_empty() {
                continue;
            }
            shown += cheats.len();
            let folded = self.folded.contains(&title);
            rows.push(self.section(title, cheats.len(), folded, !rows.is_empty(), cx));
            if !folded {
                rows.extend(cheats.into_iter().map(|(at, number)| self.cheat_row(at, number, cx)));
            }
        }
        let filter = div()
            .h(px(38.))
            .flex()
            .items_center()
            .pl(t.u(3.5))
            .pr(t.u(2.))
            .gap(t.u(2.5))
            .border_b_1()
            .border_color(c.stroke_1)
            .child(text(Text::Field, "/", cx).font_weight(FontWeight::BOLD).text_color(c.accent.ink))
            .child(div().flex_1().min_w_0().child(input(&self.cheat_filter, Text::Field, cx)))
            .child(text(Text::Tag, format!("{shown:02} mods"), cx).flex_none().font_weight(FontWeight::MEDIUM).text_color(c.text_4))
            .child(self.saved_bar(cx));
        let list = panel(cx)
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(self.collections(cx))
            .child(filter)
            .children(rows)
            .when(shown == 0, |list| {
                list.child(text(Text::Meta, "No mods match the filter", cx).px(t.u(3.5)).py(t.u(4.)).text_color(c.text_3))
            });
        div()
            .flex()
            .flex_col()
            .gap(t.u(3.))
            .when(!self.running(), |column| {
                column.child(text(Text::Meta, "Trainer idle · controls unlock after launch", cx).text_color(c.text_3))
            })
            .child(list)
            .into_any_element()
    }

    fn collections(&self, cx: &Context<Self>) -> Div {
        let t = tokens(cx);
        let c = t.color;
        let chips = COLLECTIONS.iter().enumerate().map(|(at, &(name, glyph, mods))| {
            let on = self.running() && mods.iter().all(|&index| self.is_live(index));
            let color = match (on, self.running()) {
                (true, _) => c.accent.ink,
                (false, true) => c.text_2,
                (false, false) => c.text_3,
            };
            let chip = div()
                .id(("collection", at))
                .flex()
                .flex_none()
                .items_center()
                .h(px(26.))
                .px(t.u(2.25))
                .gap(t.u(1.75))
                .rounded(t.radius(Radius::Sm))
                .border_1()
                .border_color(if on { c.accent.edge } else { c.stroke_2 })
                .bg(c.hover)
                .text_color(color)
                .child(glyph.svg(13., color))
                .child(text(Text::Tag, name, cx).font_weight(FontWeight::MEDIUM))
                .aria_toggled(if on { Toggled::True } else { Toggled::False });
            control(chip, Aria::Button, name, cx).when(self.running(), |chip| {
                chip.cursor_pointer().on_press(cx.listener(move |screen, _, _, cx| {
                    for &index in mods {
                        screen.set(index, if on { 0. } else { 1. }, cx);
                    }
                }))
            })
        });
        div()
            .h(px(40.))
            .flex_none()
            .flex()
            .items_center()
            .pl(t.u(3.5))
            .pr(t.u(1.5))
            .gap(t.u(2.))
            .border_b_1()
            .border_color(c.stroke_1)
            .child(div().flex_1().min_w_0().flex().gap(t.u(1.5)).children(chips))
            .child(
                icon_button("collection-add", "Add a collection", Icon::Plus.svg(13., c.text_3), 28., cx)
                    .when(!self.running(), |add| add.opacity(0.4)),
            )
    }

    /// The right of the filter row: the save switch and RESET.
    fn saved_bar(&self, cx: &Context<Self>) -> Div {
        let t = tokens(cx);
        let c = t.color;
        let resettable = self.running() && self.active() > 0;
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(t.u(2.5))
            .child(div().w(px(1.)).h(px(16.)).bg(c.stroke_2))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(t.u(2.))
                    .child(text(Text::Tag, "Save", cx).font_weight(FontWeight::MEDIUM).text_color(if self.save_mods {
                        c.text_2
                    } else {
                        c.text_4
                    }))
                    // The switch is the one control: its label is the caption beside it.
                    .child(switch("save-switch", "Save mods", self.save_mods, cx).on_press(cx.listener(|screen, _, _, cx| {
                        screen.save_mods = !screen.save_mods;
                        cx.notify();
                    }))),
            )
            .child(
                button("reset-mods", "Reset", Variant::Outline, Role::Neutral, Size::Sm, cx)
                    .h(px(24.))
                    .when(!resettable, |reset| reset.opacity(0.4).cursor_default())
                    .when(resettable, |reset| {
                        reset.on_press(cx.listener(|screen, _, window, cx| {
                            for (at, cheat) in CHEATS.iter().enumerate() {
                                screen.set(at, cheat.default, cx);
                                screen.show_field(at, window, cx);
                            }
                        }))
                    }),
            )
    }

    fn section(&self, title: &'static str, count: usize, folded: bool, divided: bool, cx: &Context<Self>) -> AnyElement {
        let t = tokens(cx);
        let c = t.color;
        let chevron = if folded { Icon::ChevronRight } else { Icon::ChevronDown };
        div()
            .h(px(36.))
            .flex_none()
            .flex()
            .items_center()
            .px(t.u(3.5))
            .gap(t.u(2.5))
            .border_b_1()
            .when(divided, |header| header.border_t_1())
            .border_color(c.stroke_1)
            .when(title == PINNED, |header| header.child(Icon::Pin.svg(13., c.accent.base)))
            .child(text(Text::Heading, title, cx).text_color(c.text_1))
            .child(text(Text::Meta, format!("{count:02}"), cx).text_color(c.text_3))
            .child(div().flex_1())
            .child(icon_button(SharedString::from(title), title, chevron.svg(13., c.text_3), 26., cx).aria_expanded(!folded).on_press(
                cx.listener(move |screen, _, _, cx| {
                    match screen.folded.iter().position(|&folded| folded == title) {
                        Some(at) => drop(screen.folded.remove(at)),
                        None => screen.folded.push(title),
                    }
                    cx.notify();
                }),
            ))
            .into_any_element()
    }

    fn cheat_row(&self, index: usize, number: usize, cx: &Context<Self>) -> AnyElement {
        let t = tokens(cx);
        let c = t.color;
        let cheat = &CHEATS[index];
        let (live, running, pinned) = (self.is_live(index), self.running(), self.pinned[index]);
        let name_color = match (live, running) {
            (true, _) => c.text_1,
            (false, true) => c.text_2,
            (false, false) => c.text_3,
        };
        let pin_lit = c.text_1;
        div()
            .id(("cheat", index))
            .h(px(42.))
            .flex_none()
            .flex()
            .items_center()
            .px(t.u(3.5))
            .gap(t.u(3.))
            .border_b_1()
            .border_color(c.stroke_1)
            .map(|row| match live {
                true => row.bg(c.accent.soft.opacity(0.3)),
                false => row.hover(move |style| style.bg(c.hover)),
            })
            .child(
                div()
                    .w(px(48.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(t.u(2.))
                    .child(div().size(px(7.)).rounded(t.radius(Radius::Full)).border_1().map(|dot| match live {
                        true => dot.bg(c.accent.base).border_color(c.accent.base),
                        false => dot.border_color(c.stroke_3),
                    }))
                    .child(text(Text::Meta, format!("{number:02}"), cx).text_color(if live { c.accent.ink } else { c.text_3 })),
            )
            .child(
                div()
                    .flex_auto()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(t.u(2.))
                    .child(text(Text::Name, cheat.name, cx).min_w_0().truncate().text_color(name_color))
                    .when_some(cheat.tip, |name, _| name.child(Icon::Info.svg(13., c.text_3)))
                    .child(
                        control(div().id(("pin", index)), Aria::Button, "Pin", cx)
                            .aria_toggled(if pinned { Toggled::True } else { Toggled::False })
                            .group("pin")
                            .size(px(22.))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .on_press(cx.listener(move |screen, _, _, cx| {
                                screen.pinned[index] = !screen.pinned[index];
                                cx.notify();
                            }))
                            .child(match pinned {
                                true => Icon::Pin.svg(12., c.accent.base),
                                false => Icon::Pin.svg(12., c.text_4).group_hover("pin", move |style| style.text_color(pin_lit)),
                            }),
                    ),
            )
            .child(
                div()
                    .flex_initial()
                    .min_w_0()
                    .flex()
                    .justify_end()
                    .gap(t.u(1.))
                    .children(cheat.keys.iter().enumerate().map(|(slot, &key)| keycap(("cap", index * 2 + slot), key, cx))),
            )
            .child(
                div()
                    .min_w(px(CONTROL_WIDTH))
                    .flex_none()
                    .flex()
                    .justify_end()
                    .gap(t.u(2.))
                    .opacity(if running { 1. } else { 0.4 })
                    .child(self.control(index, cx)),
            )
            .into_any_element()
    }
}

/// A dashed card that stands in for content that is not there.
fn notice(tag: &'static str, title: SharedString, body: &'static str, cx: &Context<ImpulseScreen>) -> Div {
    let t = tokens(cx);
    let c = t.color;
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(t.u(3.5))
        .px(t.u(6.))
        .py(t.u(14.))
        .rounded(t.radius(Radius::Xl))
        .border_1()
        .border_dashed()
        .border_color(c.stroke_3)
        .child(text(Text::Eyebrow, tag, cx).text_color(c.text_3))
        .child(text(Text::Title, title, cx).text_color(c.text_1))
        .child(text(Text::Body, body, cx).max_w(px(420.)).text_center().text_color(c.text_2))
}
