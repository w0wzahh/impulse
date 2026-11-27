use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, div, prelude::*, px};
use tweak_ui::{Role, widgets::callout};

use crate::stories::{page, section, view};

const ROLES: [Role; 6] = [Role::Accent, Role::Neutral, Role::Success, Role::Warning, Role::Danger, Role::Info];
const TEXT: &str = "The trainer may not match it yet. Launch anyway or wait for an update.";

struct Callouts([bool; 2]);

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Callouts([true, false]))
}

impl Render for Callouts {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let wide = |note| div().w(px(420.)).child(note);
        page(cx)
            .child(section("TONES", cx).children(ROLES.map(|role| wide(callout(role, format!("{role:?}")).description(TEXT)))))
            .child(section("TITLE ONLY", cx).child(wide(callout(Role::Info, "A newer build is out"))))
            .child(
                section("GLYPH", cx)
                    .child(wide(callout(Role::Warning, "A newer build is out").description(TEXT).glyph("icons/circle-alert.svg"))),
            )
            .child(section("COLLAPSIBLE", cx).children(self.0.iter().enumerate().map(|(at, &open)| {
                let note = callout(Role::Neutral, format!("Details {}", at + 1)).description(TEXT).collapsible(("fold", at), open, {
                    let this = cx.weak_entity();
                    move |open, _, cx| {
                        this.update(cx, |this, cx| {
                            this.0[at] = open;
                            cx.notify();
                        })
                        .ok();
                    }
                });
                wide(note)
            })))
    }
}
