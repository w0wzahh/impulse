use std::{
    cell::RefCell,
    collections::HashMap,
    rc::{Rc, Weak},
};

use gpui_kit::{
    App, AppContext, Bounds, Entity, Global, GlobalElementId, IntoElement, ParentElement, Pixels, RenderOnce, WeakEntity, Window, WindowId,
    base::TooltipOverlay, canvas, div, prelude::*, px,
};

/// The trigger the overlay is for, or about to be: who asked, whether it is still drawn, and where it was.
pub(super) struct Active {
    pub id: GlobalElementId,
    pub lifetime: Weak<()>,
    pub shown: Bounds<Pixels>,
    /// Where the trigger was drawn last.
    pub now: Bounds<Pixels>,
}

#[derive(Default)]
pub(super) struct State {
    pub active: Option<Active>,
}

#[derive(Clone)]
pub(super) struct Handle {
    pub state: Rc<RefCell<State>>,
    pub overlay: WeakEntity<TooltipOverlay>,
}

#[derive(Default)]
struct Layers(HashMap<WindowId, Handle>);

impl Global for Layers {}

pub(super) fn of(window: &Window, cx: &App) -> Option<Handle> {
    cx.try_global::<Layers>()?.0.get(&window.window_handle().window_id()).cloned()
}

/// Hides what is shown or waiting, for `state`'s trigger: nobody is the active one any more.
pub(super) fn hide(handle: &Handle, window: &mut Window, cx: &mut App) {
    handle.state.borrow_mut().active = None;
    let overlay = handle.overlay.clone();
    // Not in a draw: a notify there would not repaint.
    window.defer(cx, move |_, cx| drop(overlay.update(cx, |overlay, cx| overlay.hide(cx))));
}

/// A window's tooltips, made once and mounted once at its root, over the page: `Tip`s on the window's elements show
/// through it, none without it. The delay before one shows, the grace period in which the next shows at once, and the
/// side it goes to are gpui-base's overlay's; `TooltipDefaults` sets the timing for the app.
#[derive(Clone, IntoElement)]
pub struct TipLayer {
    overlay: Entity<TooltipOverlay>,
    state: Rc<RefCell<State>>,
}

impl TipLayer {
    pub fn new(window: &Window, cx: &mut App) -> Self {
        let overlay = cx.new(|_| TooltipOverlay::new());
        let state = Rc::new(RefCell::new(State::default()));
        let id = window.window_handle().window_id();
        cx.default_global::<Layers>().0.insert(id, Handle { state: Rc::clone(&state), overlay: overlay.downgrade() });
        cx.observe_release(&overlay, move |_, cx| drop(cx.default_global::<Layers>().0.remove(&id))).detach();
        Self { overlay, state }
    }
}

impl RenderOnce for TipLayer {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let handle = Handle { state: self.state, overlay: self.overlay.downgrade() };
        // Painted after the page's triggers: a trigger that is gone, or has moved, takes its tip with it.
        let watch = canvas(
            |_, _, _| (),
            move |_, _, window, cx| {
                let gone = handle
                    .state
                    .borrow()
                    .active
                    .as_ref()
                    .is_some_and(|active| active.lifetime.upgrade().is_none() || active.now != active.shown);
                if gone {
                    hide(&handle, window, cx);
                }
            },
        );
        div().child(self.overlay).child(watch.size(px(0.)))
    }
}
