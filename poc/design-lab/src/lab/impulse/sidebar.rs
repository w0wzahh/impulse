//! The game list at the left: favorites first, a filter, `+ ADD`.

use gpui_kit::{Context, Div, FontWeight, IntoElement, Role as Aria, Stateful, div, prelude::*, px};

use super::{
    ImpulseScreen,
    data::{GAMES, Support},
    square,
};
use crate::{
    design::{
        Text, tokens,
        widgets::{Edge, ListBox, Press, anchor, bar, control, frame, input, list_row, text},
    },
    lab::{icons::Icon, tours},
};

pub(super) const WIDTH: f32 = 248.;

impl ImpulseScreen {
    pub(super) fn sidebar(&self, cx: &Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let c = t.color;
        let query = self.library_filter.read(cx).value().to_lowercase();
        // Favorites first; the numbers follow that order and stay through the filter.
        let (starred, rest): (Vec<_>, Vec<_>) = (0..GAMES.len()).partition(|&at| self.favorites[at]);
        let mut number = 0;
        let sections: Vec<_> = [("Favorites", starred), ("Games", rest)]
            .into_iter()
            .map(|(title, section)| {
                let shown = section
                    .into_iter()
                    .map(|at| {
                        number += 1;
                        (at, number)
                    })
                    .filter(|&(at, _)| query.is_empty() || GAMES[at].name.to_lowercase().contains(&query));
                (title, shown.collect())
            })
            .filter(|(_, shown): &(_, Vec<_>)| !shown.is_empty())
            .collect();
        let current = sections.iter().flat_map(|(_, shown)| shown).position(|&(at, _)| at == self.open);
        let list = div().id("games").flex_1().min_h_0().pt(t.u(1.)).pb(t.u(3.)).flex().flex_col().overflow_y_scroll();
        let mut games = ListBox::new(list, "Games", current).when(sections.is_empty(), |games| {
            games.child(text(Text::Meta, "No games match", cx).px(t.u(4.)).py(t.u(2.5)).text_color(c.text_3))
        });
        for (title, shown) in sections {
            let heading = div()
                .h(px(26.))
                .flex_none()
                .flex()
                .items_center()
                .px(t.u(4.))
                .gap(t.u(1.75))
                .child(text(Text::Eyebrow, title, cx).text_color(c.text_3))
                .child(text(Text::Eyebrow, format!("{:02}", shown.len()), cx).text_color(c.text_4));
            games = games.child(heading).rows(shown.into_iter().map(|(at, number)| self.game_row(at, number, cx)));
        }
        bar(Edge::Right, cx)
            .size_full()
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
            .child(anchor(tours::anchor::GAMES, games))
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

    fn game_row(&self, at: usize, number: usize, cx: &Context<Self>) -> Stateful<Div> {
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
        control(list_row(("game", at), current, cx), Aria::ListBoxOption, game.name, cx)
            .h(px(36.))
            .flex_none()
            .pl(t.u(4.))
            .pr(t.u(3.5))
            .gap(t.u(2.5))
            .rounded_none()
            .on_activate(cx.listener(move |screen, _, _, cx| {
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
    }
}
