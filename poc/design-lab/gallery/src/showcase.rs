//! A sample app screen built only from `design`: what each knob changes, side by side.

use gpui_kit::{App, Context, Div, FontWeight, IntoElement, ParentElement, Role as Aria, Styled, div, prelude::*, px};

use tweak_ui::{
    Radius, Role, tokens,
    widgets::{ListBox, Press, Size, Variant, badge, button, control, eyebrow, figure, hint, name, panel, pop, switch, title},
};

use crate::app::Gallery;

const GAMES: [(&str, &str); 6] = [
    ("Cyberpunk 2077", "12"),
    ("Elden Ring", "34"),
    ("Baldur's Gate 3", "8"),
    ("Hades II", "5"),
    ("Starfield", "21"),
    ("Hollow Knight", "3"),
];

const STATS: [(&str, &str, &str, Role); 3] = [
    ("PLAYTIME", "142 h", "+3 h this week", Role::Success),
    ("MODS ON", "7", "2 need an update", Role::Warning),
    ("CRASHES", "0", "since 1.6", Role::Info),
];

const TOGGLES: [(&str, &str); 3] = [
    ("Hotkeys in game", "Keys work while the game has focus"),
    ("Sound cues", "A tone when a mod changes"),
    ("Start with Windows", "Sits in the tray"),
];

impl Gallery {
    pub(super) fn showcase(&self, cx: &Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let gap = t.u(4.);
        div().flex_1().min_w_0().flex().gap(gap).p(gap).child(self.sidebar(cx)).child(
            div()
                .id("gallery")
                .overflow_y_scroll()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(gap)
                .child(header(cx))
                .child(div().flex().gap(gap).children(STATS.map(|stat| stat_card(stat, cx))))
                .child(div().flex().gap(gap).child(buttons(cx)).child(self.controls(cx)))
                .child(div().flex().gap(gap).items_start().child(alert(cx)).child(menu(cx)))
                .child(self.form(cx)),
        )
    }

    fn sidebar(&self, cx: &Context<Self>) -> Div {
        let t = tokens(cx);
        let c = t.color;
        panel(cx)
            .w(px(240.))
            .flex_none()
            .flex()
            .flex_col()
            .p(t.u(3.))
            .gap(t.u(1.))
            .child(eyebrow("LIBRARY", cx).px(t.u(2.)).pb(t.u(1.)))
            .child(ListBox::new(div().id("library").flex().flex_col().gap(t.u(1.)), "Library", Some(self.picked_row)).rows(
                GAMES.iter().enumerate().map(|(index, &(name, mods))| {
                    let picked = index == self.picked_row;
                    control(div().id(("game", index)), Aria::ListBoxOption, name, cx)
                        .flex()
                        .items_center()
                        .gap(t.u(2.5))
                        .h(px(36.))
                        .px(t.u(2.))
                        .rounded(t.radius(Radius::Base))
                        .cursor_pointer()
                        .map(|row| match picked {
                            true => row.bg(c.accent.soft).text_color(c.accent.ink),
                            false => row.text_color(c.text_2).hover(move |style| style.bg(c.hover).text_color(c.text_1)),
                        })
                        .on_activate(cx.listener(move |lab, _, _, cx| {
                            lab.picked_row = index;
                            cx.notify();
                        }))
                        .child(div().size(px(22.)).flex_none().rounded(t.radius(Radius::Sm)).bg(if picked {
                            c.accent.base
                        } else {
                            c.stroke_2
                        }))
                        .child(div().flex_1().min_w_0().truncate().text_size(t.text(13.5)).child(name))
                        .child(hint(mods, cx))
                }),
            ))
    }

    fn controls(&self, cx: &Context<Self>) -> Div {
        let t = tokens(cx);
        card("SETTINGS", cx).children(TOGGLES.iter().enumerate().map(|(index, &(title, about))| {
            div()
                .flex()
                .items_center()
                .gap(t.u(4.))
                .child(div().flex_1().flex().flex_col().gap(px(2.)).child(name(title, cx)).child(hint(about, cx)))
                .child(switch(("toggle", index), title, self.toggles[index], cx).on_press(cx.listener(move |lab, _, _, cx| {
                    lab.toggles[index] = !lab.toggles[index];
                    cx.notify();
                })))
        }))
    }
}

fn header(cx: &Context<Gallery>) -> Div {
    let gap = tokens(cx).u(2.);
    div()
        .flex()
        .items_end()
        .justify_between()
        .gap(gap)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(title("Cyberpunk 2077", cx))
                .child(hint("Trainer 2.1 · 12 mods · last played today", cx)),
        )
        .child(
            div()
                .flex()
                .gap(gap)
                .child(
                    button("tweaks", "Tweaks", Variant::Ghost, Role::Neutral, Size::Lg, cx)
                        .on_press(cx.listener(|lab, _, _, cx| lab.show_tweaks(!lab.tweaks, cx))),
                )
                .child(button("trainer", "Trainer", Variant::Outline, Role::Neutral, Size::Lg, cx))
                .child(button("launch", "Launch", Variant::Solid, Role::Accent, Size::Lg, cx)),
        )
}

pub(super) fn card(name: &'static str, cx: &App) -> Div {
    let t = tokens(cx);
    panel(cx).flex_1().min_w_0().flex().flex_col().gap(t.u(3.)).p(t.u(4.)).child(eyebrow(name, cx))
}

fn stat_card((name, value, note, role): (&'static str, &'static str, &'static str, Role), cx: &App) -> Div {
    card(name, cx).child(figure(value, cx)).child(div().flex().child(badge(note, role, cx)))
}

fn buttons(cx: &App) -> Div {
    let t = tokens(cx);
    let roles = [Role::Accent, Role::Neutral, Role::Danger];
    let variants = [(Variant::Solid, "Solid"), (Variant::Soft, "Soft"), (Variant::Outline, "Outline"), (Variant::Ghost, "Ghost")];
    card("BUTTONS", cx)
        .children(roles.iter().enumerate().map(|(row, &role)| {
            div().flex().flex_wrap().gap(t.u(2.)).children(
                variants
                    .iter()
                    .enumerate()
                    .map(|(col, &(variant, name))| button(("button", row * 4 + col), name, variant, role, Size::Md, cx)),
            )
        }))
        .child(
            div().flex().flex_wrap().gap(t.u(1.5)).children(
                [Role::Accent, Role::Neutral, Role::Success, Role::Warning, Role::Danger, Role::Info]
                    .map(|role| badge(format!("{role:?}"), role, cx)),
            ),
        )
}

fn alert(cx: &App) -> Div {
    let t = tokens(cx);
    let tone = t.color.warning;
    div()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(2.))
        .p(t.u(3.))
        .rounded(t.radius(Radius::Lg))
        .bg(tone.soft)
        .border_1()
        .border_color(tone.edge)
        .child(div().text_color(tone.ink).font_weight(FontWeight::SEMIBOLD).text_size(t.text(13.5)).child("A newer build is out"))
        .child(
            div()
                .text_color(t.color.text_2)
                .text_size(t.text(12.5))
                .child("The trainer may not match it yet. Launch anyway or wait for an update."),
        )
}

fn menu(cx: &App) -> Div {
    let t = tokens(cx);
    let c = t.color;
    let item = |index: usize, text: &'static str, danger: bool| {
        let (ink, wash) = if danger { (c.danger.ink, c.danger.soft) } else { (c.text_2, c.hover) };
        div()
            .id(("menu", index))
            .flex()
            .items_center()
            .h(px(32.))
            .px(t.u(2.5))
            .rounded(t.radius(Radius::Sm))
            .text_size(t.text(13.))
            .text_color(ink)
            .cursor_pointer()
            .hover(move |style| style.bg(wash))
            .child(text)
    };
    pop(cx)
        .w(px(220.))
        .flex_none()
        .flex()
        .flex_col()
        .p(t.u(1.))
        .child(item(0, "Open game folder", false))
        .child(item(1, "Copy launch options", false))
        .child(div().h(px(1.)).my(t.u(1.)).bg(c.stroke_1))
        .child(item(2, "Remove from library", true))
}
