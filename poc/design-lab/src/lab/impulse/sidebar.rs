//! The game list at the left: favorites first, a filter, `+ ADD`.

use gpui_kit::{AnyElement, Context, FontWeight, IntoElement, Role as Aria, div, prelude::*, px};

use super::{
    ImpulseScreen,
    data::{GAMES, Support},
    square,
};
use crate::{
    design::{
        Text, tokens,
        widgets::{Edge, Press, bar, control, frame, input, list_row, text},
    },
    lab::icons::Icon,
};

const WIDTH: f32 = 248.;

impl ImpulseScreen {
    pub(super) fn sidebar(&self, cx: &Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let c = t.color;
        let query = self.library_filter.read(cx).value().to_lowercase();
        // Favorites first; the numbers follow that order and stay through the filter.
        let (starred, rest): (Vec<_>, Vec<_>) = (0..GAMES.len()).partition(|&at| self.favorites[at]);
        let mut rows: Vec<AnyElement> = Vec::new();
        let mut number = 0;
        for (title, section) in [("Favorites", starred), ("Games", rest)] {
            let numbered: Vec<_> = section
                .into_iter()
                .map(|at| {
                    number += 1;
                    (at, number)
                })
                .collect();
            let shown: Vec<_> =
                numbered.into_iter().filter(|&(at, _)| query.is_empty() || GAMES[at].name.to_lowercase().contains(&query)).collect();
            if shown.is_empty() {
                continue;
            }
            rows.push(
                div()
                    .h(px(26.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .px(t.u(4.))
                    .gap(t.u(1.75))
                    .child(text(Text::Eyebrow, title, cx).text_color(c.text_3))
                    .child(text(Text::Eyebrow, format!("{:02}", shown.len()), cx).text_color(c.text_4))
                    .into_any_element(),
            );
            rows.extend(shown.into_iter().map(|(at, number)| self.game_row(at, number, cx)));
        }
        if rows.is_empty() {
            rows.push(text(Text::Meta, "No games match", cx).px(t.u(4.)).py(t.u(2.5)).text_color(c.text_3).into_any_element());
        }
        bar(Edge::Right, cx)
            .w(px(WIDTH))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(44.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .pl(t.u(4.))
                    .pr(t.u(2.5))
                    .gap(t.u(1.75))
                    .border_b_1()
                    .border_color(c.stroke_1)
                    .child(text(Text::Meta, "Games", cx).text_color(c.text_3))
                    .child(text(Text::Meta, "/", cx).text_color(c.text_4))
                    .child(text(Text::Meta, GAMES.len().to_string(), cx).text_color(c.text_2)),
            )
            .child(
                frame(cx)
                    .h(px(34.))
                    .flex_none()
                    .mx(t.u(3.))
                    .mt(t.u(2.5))
                    .mb(t.u(1.5))
                    .px(t.u(2.5))
                    .flex()
                    .items_center()
                    .gap(t.u(2.))
                    .child(text(Text::Field, "/", cx).font_weight(FontWeight::BOLD).text_color(c.accent.ink))
                    .child(div().flex_1().min_w_0().child(input(&self.library_filter, Text::Field, cx))),
            )
            .child(div().id("games").flex_1().min_h_0().pt(t.u(1.)).pb(t.u(3.)).flex().flex_col().children(rows).overflow_y_scroll())
            .child(
                div()
                    .id("add")
                    .h(px(44.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .px(t.u(4.))
                    .border_t_1()
                    .border_color(c.stroke_1)
                    .cursor_pointer()
                    .text_color(c.text_3)
                    .hover(move |style| style.text_color(c.text_1))
                    .child(text(Text::Meta, "+ Add", cx)),
            )
    }

    fn game_row(&self, at: usize, number: usize, cx: &Context<Self>) -> AnyElement {
        let t = tokens(cx);
        let c = t.color;
        let game = &GAMES[at];
        let current = at == self.open;
        let faint = game.support == Support::NoTrainer;
        let name_color = match (current, faint) {
            (true, _) => c.accent.ink,
            (false, true) => c.text_3,
            (false, false) => c.text_2,
        };
        // A tab stop per game for now; roving focus belongs to the list.
        control(list_row(("game", at), current, cx), Aria::ListBoxOption, game.name, cx)
            .aria_selected(current)
            .h(px(36.))
            .flex_none()
            .pl(t.u(4.))
            .pr(t.u(3.5))
            .gap(t.u(2.5))
            .rounded_none()
            .on_press(cx.listener(move |screen, _, _, cx| {
                screen.open = at;
                screen.menu = None;
                cx.notify();
            }))
            .child(div().w(px(8.)).flex_none().when(current, |cell| cell.child(square(6., c.accent.base, cx))))
            .child(text(Text::Meta, format!("{number:02}"), cx).w(px(22.)).flex_none().text_color(if current {
                c.accent.ink
            } else {
                c.text_3
            }))
            .child(text(Text::Name, game.name, cx).text_size(t.text(13.)).flex_1().min_w_0().truncate().text_color(name_color))
            .when(self.live.is_some_and(|(game, _)| game == at), |row| row.child(text(Text::Tag, "Live", cx).text_color(c.accent.ink)))
            .when(game.support == Support::UpdatePending, |row| row.child(Icon::Warn.svg(14., c.warning.base)))
            .into_any_element()
    }
}
