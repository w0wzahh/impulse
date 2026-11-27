//! The gallery's form card: the kit's form controls over sample state.

use gpui_kit::{App, AppContext, ClickEvent, Context, Div, Entity, Window, component::input::InputState, div, prelude::*};

use tweak_ui::{
    Text, tokens,
    widgets::{Check, checkbox, eyebrow, hint, number_input, radio_group, tabs, text},
};

use crate::{app::Gallery, showcase::card};

const NOTIFY: [&str; 3] = ["Overlay", "Sound cues", "Auto update"];
const QUALITY: [&str; 3] = ["Low", "Medium", "High"];
const PAGES: [&str; 3] = ["Mods", "Hotkeys", "About"];

pub(super) struct Form {
    checks: [bool; NOTIFY.len()],
    quality: usize,
    page: usize,
    fps: Entity<InputState>,
}

impl Form {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let fps = cx.new(|cx| InputState::new(window, cx).step(1.).min(1.).max(60.).default_value("30"));
        Self { checks: [true, false, true], quality: 1, page: 0, fps }
    }
}

/// A checkbox and its label; the box takes the press.
fn item(
    label: &'static str,
    check: Check,
    id: &'static str,
    on_press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    div().flex().items_center().gap(tokens(cx).u(2.5)).child(checkbox(id, label, check).on_press(on_press)).child(text(
        Text::Body,
        label,
        cx,
    ))
}

impl Gallery {
    pub(super) fn form(&self, cx: &Context<Self>) -> Div {
        let t = tokens(cx);
        let form = &self.form;
        let on = form.checks.iter().filter(|&&on| on).count();
        let all = match on {
            0 => Check::Off,
            n if n == NOTIFY.len() => Check::On,
            _ => Check::Mixed,
        };
        let (lab, picker) = (cx.weak_entity(), cx.weak_entity());
        let column = |title: &'static str| div().flex().flex_col().gap(t.u(2.5)).child(eyebrow(title, cx));
        card("FORM", cx)
            .child(tabs("form-tabs", "Pages", PAGES, form.page, move |at, _, cx| {
                drop(lab.update(cx, |lab, cx| {
                    lab.form.page = at;
                    cx.notify();
                }))
            }))
            .child(hint(format!("The {} page.", PAGES[form.page].to_lowercase()), cx))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(t.u(10.))
                    .child(
                        column("NOTIFY")
                            .child(item(
                                "All",
                                all,
                                "notify-all",
                                cx.listener(move |lab, _, _, cx| {
                                    lab.form.checks.fill(on < NOTIFY.len());
                                    cx.notify();
                                }),
                                cx,
                            ))
                            .children(NOTIFY.iter().enumerate().map(|(index, &label)| {
                                item(
                                    label,
                                    Check::from(form.checks[index]),
                                    label,
                                    cx.listener(move |lab, _, _, cx| {
                                        lab.form.checks[index] = !lab.form.checks[index];
                                        cx.notify();
                                    }),
                                    cx,
                                )
                            })),
                    )
                    .child(column("QUALITY").child(radio_group("quality", "Quality", QUALITY, form.quality, move |at, _, cx| {
                        drop(picker.update(cx, |lab, cx| {
                            lab.form.quality = at;
                            cx.notify();
                        }))
                    })))
                    .child(column("MAX FPS").child(number_input(&form.fps, "Max fps"))),
            )
    }
}
