use std::rc::Rc;

use gpui_kit::{
    App, Bounds, CursorStyle, DispatchPhase, ElementId, HitboxBehavior, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, RenderOnce, ScrollEvent, Styled, Window, canvas, fill, point, px, size,
};

use crate::design::tokens;

const HEIGHT: f32 = 18.;
const TRACK: f32 = 4.;
const THUMB: f32 = 14.;
/// A tick and the gap after it, which belongs to it so a drag never falls between two.
const TICK: (f32, f32, f32) = (6., 15., 3.);

type OnChange = Rc<dyn Fn(f32, &mut Window, &mut App)>;

/// Kept by id between frames: a drag outlives the frame it started in, and wheel notches may come faster than frames.
#[derive(Default)]
struct Held {
    dragging: bool,
    /// The value drawn when a notch was sent, and the value sent.
    sent: Option<(f32, f32)>,
}

/// A value in `range`, set by a press or a drag anywhere along it.
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: f32,
    range: (f32, f32),
    steps: Option<u8>,
    muted: bool,
    disabled: bool,
    on_change: OnChange,
}

impl Slider {
    pub fn new(id: impl Into<ElementId>, value: f32, range: (f32, f32), on_change: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        Self { id: id.into(), value, range, steps: None, muted: false, disabled: false, on_change: Rc::new(on_change) }
    }

    /// Snaps to `count` positions, ends included; a ticked style draws them and the wheel moves one.
    pub fn steps(mut self, count: u8) -> Self {
        self.steps = Some(count.max(2));
        self
    }

    /// Drawn without the accent: the value is set but not in effect.
    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }

    /// Takes no input, the wheel included, so the page scrolls over it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Slider {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, value, range, steps, muted, disabled, on_change } = self;
        let t = tokens(cx);
        let (c, thumb) = (t.color, t.elevation.thumb.clone());
        let lit = if muted { c.text_4 } else { c.accent.base };
        let ticks = steps.filter(|_| t.character.ticks);
        let span = range.1 - range.0;
        let snap = move |fraction: f32| match steps {
            Some(count) => (fraction * f32::from(count - 1)).round() / f32::from(count - 1),
            None => fraction,
        };
        let fraction = snap(((value - range.0) / span).clamp(0., 1.));
        let element = canvas(
            move |bounds, window, cx| {
                (window.insert_hitbox(bounds, HitboxBehavior::Normal), window.use_keyed_state(id, cx, |_, _| Held::default()))
            },
            move |bounds: Bounds<Pixels>, (hitbox, held), window, _| {
                // A track's ends sit half a thumb in, so the thumb stays inside the hitbox at either end.
                let (start, width) = match ticks {
                    Some(_) => (bounds.left(), bounds.size.width),
                    None => (bounds.left() + px(THUMB / 2.), bounds.size.width - px(THUMB)),
                };
                match ticks {
                    Some(count) => {
                        let level = (fraction * f32::from(count - 1)).round() as u8;
                        for tick in 0..count {
                            let x = bounds.left() + px(f32::from(tick) * (TICK.0 + TICK.2));
                            let cell = Bounds::new(point(x, bounds.top()), size(px(TICK.0), px(TICK.1)));
                            window.paint_quad(fill(cell, if tick <= level { lit } else { c.stroke_1 }));
                        }
                    }
                    None => {
                        let mid = bounds.center().y;
                        let track = Bounds::new(point(start, mid - px(TRACK / 2.)), size(width, px(TRACK)));
                        window.paint_quad(fill(track, c.stroke_2).corner_radii(px(TRACK / 2.)));
                        let x = start + width * fraction;
                        window.paint_quad(fill(Bounds::new(track.origin, size(x - start, px(TRACK))), lit).corner_radii(px(TRACK / 2.)));
                        let knob = Bounds::new(point(x - px(THUMB / 2.), mid - px(THUMB / 2.)), size(px(THUMB), px(THUMB)));
                        window.paint_drop_shadows(knob, px(THUMB / 2.).into(), &[thumb]);
                        window.paint_quad(fill(knob, c.thumb).corner_radii(px(THUMB / 2.)));
                    }
                }
                if disabled {
                    return;
                }
                window.set_cursor_style(CursorStyle::PointingHand, &hitbox);

                let value_at = move |x: Pixels| match ticks {
                    // The tick under the pointer, its gap included.
                    Some(count) => {
                        let tick = ((x - start) / px(TICK.0 + TICK.2)).floor().clamp(0., f32::from(count - 1));
                        range.0 + tick / f32::from(count - 1) * span
                    }
                    None => range.0 + snap(((x - start) / width).clamp(0., 1.)) * span,
                };
                if let Some(count) = steps {
                    let (change, wheel_hitbox, wheeled) = (on_change.clone(), hitbox.clone(), held.clone());
                    window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                        if phase == DispatchPhase::Bubble && wheel_hitbox.is_hovered(window) {
                            let up = event.delta.pixel_delta(window.line_height()).y > px(0.);
                            let step = span / f32::from(count - 1) * if up { 1. } else { -1. };
                            // A notch before the next frame moves on from the last one sent.
                            let from = match wheeled.read(cx).sent {
                                Some((drawn, sent)) if drawn == value => sent,
                                _ => value,
                            };
                            let to = range.0 + snap(((from + step - range.0) / span).clamp(0., 1.)) * span;
                            wheeled.update(cx, |held, _| held.sent = Some((value, to)));
                            change(to, window, cx);
                            // Keeps the page from scrolling under it.
                            cx.stop_propagation();
                        }
                    });
                }
                let (pressed, moved, dragging) = (held.clone(), held.clone(), held);
                let change = on_change.clone();
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    if phase == DispatchPhase::Bubble && event.button == MouseButton::Left && hitbox.is_hovered(window) {
                        pressed.update(cx, |held, _| held.dragging = true);
                        change(value_at(event.position.x), window, cx);
                    }
                });
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase == DispatchPhase::Bubble && event.pressed_button == Some(MouseButton::Left) && moved.read(cx).dragging {
                        on_change(value_at(event.position.x), window, cx);
                    }
                });
                // Capture: a release that something else stops still ends the drag.
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                        dragging.update(cx, |held, _| held.dragging = false);
                    }
                });
            },
        );
        match ticks {
            Some(count) => element.w(px(f32::from(count) * (TICK.0 + TICK.2))).h(px(TICK.1)),
            None => element.w_full().h(px(HEIGHT)),
        }
    }
}
