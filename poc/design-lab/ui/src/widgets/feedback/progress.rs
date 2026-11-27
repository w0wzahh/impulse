use gpui_kit::{App, ElementId, Role as Aria, SharedString, Window, div, prelude::*, px, relative};

use crate::{Role, tokens};

const HEIGHT: f32 = 6.;

/// A task's progress, from 0 to 1, named `name`: a track and its fill. Determinate only.
#[derive(IntoElement)]
pub struct Progress {
    id: ElementId,
    name: SharedString,
    value: f32,
    role: Role,
}

pub fn progress(id: impl Into<ElementId>, name: impl Into<SharedString>, value: f32) -> Progress {
    Progress { id: id.into(), name: name.into(), value: value.clamp(0., 1.), role: Role::Accent }
}

impl Progress {
    /// The fill's tone, the accent's by default.
    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }
}

impl RenderOnce for Progress {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, name, value, role } = self;
        let c = tokens(cx).color;
        let pill = px(HEIGHT / 2.);
        div()
            .id(id)
            .role(Aria::ProgressIndicator)
            .aria_label(name)
            .aria_numeric_value(f64::from(value))
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(1.)
            .h(px(HEIGHT))
            .w_full()
            .rounded(pill)
            .bg(c.stroke_2)
            .child(div().h_full().w(relative(value)).rounded(pill).bg(c.tone(role).base))
    }
}
