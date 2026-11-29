//! Impulse's main window as crates/shell lays it out, drawn only with `design`: the title bar, the library, the open
//! game's hero, the map and session panels over its mods, the status bar. A fake run (LAUNCH) unlocks the controls.

mod cheats;
mod controls;
mod data;
mod header;
mod hero;
mod panels;
mod sidebar;
mod status;

use std::{
    path::Path,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use gpui_kit::{
    App, Context, Div, Entity, IntoElement, Render, StyleRefinement, Task, Window,
    component::input::{InputEvent, InputState},
    div,
    prelude::*,
    px,
};
use tweak_ui::{Part, Radius, part, tokens, widgets::anchor};

use super::tours;
use data::{CHEATS, GAMES, Kind, PINNED};
/// Opens or closes the lab's tweaks: the title bar's gear.
pub type Toggle = Rc<dyn Fn(&mut Window, &mut App)>;

pub struct ImpulseScreen {
    tweaks: Toggle,
    /// `LAB_ART`: a picture for every hero.
    art: Option<Arc<Path>>,
    open: usize,
    favorites: Vec<bool>,
    /// The fake run: its game, live since.
    live: Option<(usize, Instant)>,
    values: Vec<f64>,
    pinned: Vec<bool>,
    folded: Vec<&'static str>,
    save_mods: bool,
    /// The cheat whose select is open.
    menu: Option<usize>,
    /// The cheat whose press shows its confirmation, until the task clears it.
    flashed: Option<usize>,
    _flash: Option<Task<()>>,
    library_filter: Entity<InputState>,
    cheat_filter: Entity<InputState>,
    /// The title bar's search: a field that finds nothing yet.
    search: Entity<InputState>,
    /// A number cheat's field, by cheat.
    fields: Vec<Option<Entity<InputState>>>,
    _clock: Option<Task<()>>,
    parts: Parts,
}

/// The regions that redraw apart: a hover in one redraws only it.
struct Parts {
    header: Entity<Part>,
    sidebar: Entity<Part>,
    pane: Entity<Part>,
    status: Entity<Part>,
}

impl ImpulseScreen {
    pub fn new(tweaks: Toggle, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut filter = |placeholder: &'static str| {
            let state = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
            cx.subscribe(&state, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            })
            .detach();
            state
        };
        let (library_filter, cheat_filter) = (filter("filter"), filter("filter mods"));
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("search 3,654 trainers"));
        let fields = CHEATS
            .iter()
            .enumerate()
            .map(|(index, cheat)| {
                let Kind::Number { set, .. } = cheat.kind else { return None };
                let state = cx.new(|cx| InputState::new(window, cx).default_value(number(cheat.default)));
                // A field without SET keeps its value on Enter or blur, then shows what was kept.
                cx.subscribe_in(&state, window, move |screen, state, event: &InputEvent, window, cx| {
                    if !set && matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                        let typed = state.read(cx).value().trim().parse().ok();
                        if let Some(value) = typed {
                            screen.set(index, value, cx);
                        }
                        screen.show_field(index, window, cx);
                    }
                })
                .detach();
                Some(state)
            })
            .collect();
        let parts = Parts {
            header: part(cx, |screen, _, cx| screen.header(cx).into_any_element()),
            sidebar: part(cx, |screen, _, cx| screen.sidebar(cx).into_any_element()),
            pane: part(cx, |screen, _, cx| screen.pane(cx).into_any_element()),
            status: part(cx, |screen, _, cx| screen.status(cx).into_any_element()),
        };
        let mut screen = Self {
            tweaks,
            art: std::env::var_os("LAB_ART").map(|path| Path::new(&path).into()),
            open: 0,
            favorites: GAMES.iter().map(|game| game.favorite).collect(),
            live: None,
            values: CHEATS.iter().map(|cheat| cheat.default).collect(),
            pinned: (0..CHEATS.len()).map(|index| PINNED.contains(&index)).collect(),
            folded: Vec::new(),
            save_mods: true,
            menu: None,
            flashed: None,
            _flash: None,
            library_filter,
            cheat_filter,
            search,
            fields,
            _clock: None,
            parts,
        };
        // `LAB_LIVE`: a run with a few mods on, for screenshots.
        if std::env::var_os("LAB_LIVE").is_some() {
            screen.launch(cx);
            for (index, value) in [(0, 1.), (2, 6.), (5, 24.), (9, 2.)] {
                screen.set(index, value, cx);
            }
        }
        screen
    }

    /// The open game is the run's.
    pub(super) fn running(&self) -> bool {
        self.live.is_some_and(|(game, _)| game == self.open)
    }

    /// Set off the value it starts at.
    fn is_on(&self, index: usize) -> bool {
        !matches!(CHEATS[index].kind, Kind::Button) && self.values[index] != CHEATS[index].default
    }

    /// On and in effect: the open game's run is live.
    fn is_live(&self, index: usize) -> bool {
        self.running() && self.is_on(index)
    }

    fn active(&self) -> usize {
        (0..CHEATS.len()).filter(|&at| self.is_on(at)).count()
    }

    /// A value within the cheat's limits; nothing without a run, as Impulse, nor for `NaN` typed in a field.
    fn set(&mut self, index: usize, value: f64, cx: &mut Context<Self>) {
        if !self.running() || !value.is_finite() {
            return;
        }
        self.values[index] = match CHEATS[index].kind {
            Kind::Slider { min, max } | Kind::Number { min, max, .. } => value.clamp(min, max),
            _ => value,
        };
        cx.notify();
    }

    /// A number cheat's field shows its value again.
    fn show_field(&self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(field) = &self.fields[index] {
            let shown = number(self.values[index]);
            field.update(cx, |field, cx| field.set_value(shown, window, cx));
        }
    }

    /// A press's confirmation, for a moment.
    fn flash(&mut self, index: usize, cx: &mut Context<Self>) {
        if !self.running() {
            return;
        }
        self.flashed = Some(index);
        self._flash = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(900)).await;
            this.update(cx, |screen, cx| {
                screen.flashed = None;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    /// Closes an open select: it would draw over the tweaks.
    pub fn close_menu(&mut self, cx: &mut Context<Self>) {
        if self.menu.take().is_some() {
            cx.notify();
        }
    }

    fn launch(&mut self, cx: &mut Context<Self>) {
        self.live = Some((self.open, Instant::now()));
        // The session clock: one repaint a second of the pane, which shows it.
        let pane = self.parts.pane.downgrade();
        self._clock = Some(cx.spawn(async move |_, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                if pane.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        }));
        cx.notify();
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        (self.live, self._clock) = (None, None);
        cx.notify();
    }

    fn pane(&self, cx: &Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let gap = t.u(4.);
        let row = div().flex().items_stretch().gap(gap).child(self.map_panel(cx).flex_1().min_w_0()).child(self.session_panel(cx));
        let body = div()
            .flex()
            .flex_col()
            .gap(t.u(5.))
            .px(t.u(6.))
            .pt(t.u(5.))
            .pb(t.u(7.))
            .child(row)
            .child(anchor(tours::anchor::MODS, self.cheats(cx)));
        div().id("pane").size_full().flex().flex_col().overflow_y_scroll().child(self.hero(cx)).child(body)
    }
}

impl Render for ImpulseScreen {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let Parts { header, sidebar, pane, status } = &self.parts;
        let style = StyleRefinement::default;
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(header.clone().cached(style().h(px(52.)).flex_none()))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(sidebar.clone().cached(style().w(px(sidebar::WIDTH)).flex_none().h_full()))
                    .child(pane.clone().cached(style().flex_1().min_w_0().h_full())),
            )
            .child(status.clone().cached(style().h(px(30.)).flex_none()))
    }
}

/// Impulse's accent square; a dot in a rounded style.
fn square(side: f32, color: impl Into<gpui_kit::Hsla>, cx: &App) -> Div {
    div().size(px(side)).flex_none().rounded(tokens(cx).radius(Radius::Full)).bg(color.into())
}

/// `25000`, `1.5`: a value as a field or a cap shows it.
fn number(value: f64) -> String {
    let rounded = (value * 100.).round() / 100.;
    if rounded.fract() == 0. { format!("{rounded:.0}") } else { format!("{rounded}") }
}
