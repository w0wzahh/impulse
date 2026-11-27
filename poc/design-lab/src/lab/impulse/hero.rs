//! The open game's hero: its art under two fades, the run's button and the game's actions, its title and meta.

use gpui_kit::{
    Context, Div, IntoElement, ObjectFit, SharedString, Stateful, Toggled, div, img, linear_color_stop, linear_gradient, prelude::*, px,
    relative,
};

use super::{
    ImpulseScreen,
    data::{CHEATS, GAMES, Support},
    square,
};
use crate::{
    design::{
        Radius, Role, Text, tokens,
        widgets::{Press, Size, Variant, anchor, pressable, text},
    },
    lab::{icons::Icon, tours},
};

impl ImpulseScreen {
    pub(super) fn hero(&self, cx: &Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let (c, page) = (t.color, t.stage.base);
        let game = &GAMES[self.open];
        let cover = || div().absolute().top_0().left_0().size_full();
        // Art fades into the page; without it the stage shows through the accent's glow.
        let art = match &self.art {
            Some(path) => vec![
                cover().child(img(path.clone()).size_full().object_fit(ObjectFit::Cover).grayscale(game.support == Support::NoTrainer)),
                cover().bg(linear_gradient(90., linear_color_stop(page.opacity(0.94), 0.), linear_color_stop(page.opacity(0.15), 0.8))),
                cover().bg(linear_gradient(180., linear_color_stop(page.opacity(0.), 0.4), linear_color_stop(page, 1.))),
            ],
            None => {
                vec![cover().bg(linear_gradient(120., linear_color_stop(page.opacity(0.), 0.35), linear_color_stop(c.accent.soft, 1.)))]
            }
        };
        div()
            .relative()
            .min_h(px(230.))
            .flex_none()
            .flex()
            .flex_col()
            .justify_between()
            .gap(t.u(5.))
            .px(t.u(6.))
            .pt(t.u(4.))
            .pb(t.u(5.5))
            .overflow_hidden()
            .border_b_1()
            .border_color(c.stroke_1)
            .children(art)
            .child(self.actions(cx))
            .child(self.title(cx).relative())
    }

    fn actions(&self, cx: &Context<Self>) -> Div {
        let t = tokens(cx);
        let c = t.color;
        let favorite = self.favorites[self.open];
        // Over art an outline needs the page under it, beneath its own hover wash.
        let scrim = |button: Stateful<Div>| match self.art {
            Some(_) => div().rounded(t.radius(Radius::Base)).bg(c.scrim).child(button),
            None => div().child(button),
        };
        let square_button = |id: &'static str, name: &'static str, glyph: Icon, color| {
            pressable(id, name, Variant::Outline, Role::Neutral, Size::Lg, cx).w(px(38.)).px_0().child(glyph.svg(15., color))
        };
        let star = if favorite { (Icon::StarFill, c.accent.base) } else { (Icon::Star, c.text_2) };
        // One run at a time: another game's hides LAUNCH.
        let run = match (self.running(), self.live.is_some()) {
            (true, _) => Some(scrim(
                pressable("stop", "Stop", Variant::Outline, Role::Accent, Size::Lg, cx)
                    .on_press(cx.listener(|screen, _, _, cx| screen.stop(cx)))
                    .child(square(9., c.accent.base, cx))
                    .child("Stop"),
            )),
            (false, true) => None,
            (false, false) => Some(
                div().child(anchor(
                    tours::anchor::LAUNCH,
                    pressable("launch", "Launch and attach", Variant::Solid, Role::Accent, Size::Lg, cx)
                        .pl(t.u(4.))
                        .pr(t.u(2.5))
                        .gap(t.u(3.))
                        .on_press(cx.listener(|screen, _, _, cx| screen.launch(cx)))
                        .child(Icon::Play.svg(13., c.accent.fg))
                        .child("Launch + attach")
                        .child(
                            text(Text::Tag, "Enter", cx)
                                .px(px(6.))
                                .py(px(2.))
                                .rounded(t.radius(Radius::Sm))
                                .border_1()
                                .border_color(c.accent.fg.opacity(0.45)),
                        ),
                )),
            ),
        };
        div()
            .relative()
            .flex()
            .justify_end()
            .gap(t.u(2.))
            .children(run)
            .when(self.running(), |bar| {
                bar.child(scrim(
                    pressable("overlay", "Overlay", Variant::Outline, Role::Neutral, Size::Lg, cx)
                        .text_color(c.text_1)
                        .child(Icon::Layers.svg(14., c.text_1))
                        .child("Overlay")
                        .child(div().text_color(c.text_3).child("Shift+F1")),
                ))
            })
            .child(scrim(
                square_button("favorite", "Favorite", star.0, star.1)
                    .aria_toggled(if favorite { Toggled::True } else { Toggled::False })
                    .on_press(cx.listener(|screen, _, _, cx| {
                        screen.favorites[screen.open] = !screen.favorites[screen.open];
                        cx.notify();
                    })),
            ))
            .children(
                [
                    ("folder", "Open the game's folder", Icon::Folder),
                    ("launcher", "Open in its launcher", Icon::External),
                    ("source", "More", Icon::More),
                ]
                .map(|(id, name, glyph)| scrim(square_button(id, name, glyph, c.text_2))),
            )
    }

    /// The name over its mods, version, store and play time.
    fn title(&self, cx: &Context<Self>) -> Div {
        let t = tokens(cx);
        let c = t.color;
        let game = &GAMES[self.open];
        let has_trainer = game.support != Support::NoTrainer;
        let meta = |content: SharedString| text(Text::Meta, content, cx).text_size(t.text(12.));
        let slash = || meta("/".into()).text_color(c.text_4);
        let mods: SharedString = if has_trainer { format!("{} mods", CHEATS.len()).into() } else { "No trainer".into() };
        let version =
            div().flex().items_center().gap(t.u(1.5)).child(meta(format!("v{}", game.version).into())).map(|version| match game.support {
                Support::Ready => version.child(Icon::Check.svg(13., c.accent.base)),
                Support::UpdatePending => version.child(meta("Update pending".into()).text_color(c.warning.ink)),
                Support::NoTrainer => version,
            });
        let facts = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(t.u(2.5))
            .gap_y(t.u(1.))
            .text_color(c.text_2)
            .child(meta(mods))
            .child(slash())
            .child(version)
            .child(slash())
            .child(meta(game.store.into()))
            .child(slash())
            .child(meta(format!("{:.1} h played", game.hours).into()))
            .child(slash())
            .child(meta(format!("{} sessions", game.sessions).into()));
        let display = t.character.of_text(Text::Display).size;
        div()
            .flex()
            .flex_col()
            .gap(t.text(display * 0.18))
            .child(text(Text::Display, game.name, cx).line_height(relative(0.95)).text_color(if has_trainer { c.text_1 } else { c.text_2 }))
            .child(facts)
    }
}
