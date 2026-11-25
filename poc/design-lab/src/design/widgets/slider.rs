use std::rc::Rc;

use gpui_kit::{
    App, Bounds, CursorStyle, DispatchPhase, ElementId, HitboxBehavior, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Styled, Window, canvas, fill, point, px, size,
};

use crate::design::tokens;

const HEIGHT: f32 = 18.;
const TRACK: f32 = 4.;
const THUMB: f32 = 14.;

/// A value in `range`, set by a press or a drag anywhere along the track.
pub fn slider(
    id: impl Into<ElementId>,
    value: f32,
    range: (f32, f32),
    on_change: impl Fn(f32, &mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let id = id.into();
    let t = tokens(cx);
    let (c, thumb) = (t.color, t.elevation.thumb.clone());
    let fraction = ((value - range.0) / (range.1 - range.0)).clamp(0., 1.);
    let on_change = Rc::new(on_change);
    canvas(
        // A drag outlives the frame it started in: the flag is kept by id.
        move |bounds, window, cx| (window.insert_hitbox(bounds, HitboxBehavior::Normal), window.use_keyed_state(id, cx, |_, _| false)),
        move |bounds: Bounds<Pixels>, (hitbox, dragging), window, _| {
            // The ends sit half a thumb in, so the thumb stays inside the hitbox at either end.
            let (start, span) = (bounds.left() + px(THUMB / 2.), bounds.size.width - px(THUMB));
            let mid = bounds.center().y;
            let track = Bounds::new(point(start, mid - px(TRACK / 2.)), size(span, px(TRACK)));
            window.paint_quad(fill(track, c.stroke_2).corner_radii(px(TRACK / 2.)));
            let x = start + span * fraction;
            window.paint_quad(fill(Bounds::new(track.origin, size(x - start, px(TRACK))), c.accent.base).corner_radii(px(TRACK / 2.)));
            let knob = Bounds::new(point(x - px(THUMB / 2.), mid - px(THUMB / 2.)), size(px(THUMB), px(THUMB)));
            window.paint_drop_shadows(knob, px(THUMB / 2.).into(), &[thumb]);
            window.paint_quad(fill(knob, c.thumb).corner_radii(px(THUMB / 2.)));
            window.set_cursor_style(CursorStyle::PointingHand, &hitbox);

            let value_at = move |x: Pixels| range.0 + ((x - start) / span).clamp(0., 1.) * (range.1 - range.0);
            let (pressed, moved) = (dragging.clone(), dragging.clone());
            let change = on_change.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble && event.button == MouseButton::Left && hitbox.is_hovered(window) {
                    pressed.update(cx, |dragging, _| *dragging = true);
                    change(value_at(event.position.x), window, cx);
                }
            });
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble && event.pressed_button == Some(MouseButton::Left) && *moved.read(cx) {
                    on_change(value_at(event.position.x), window, cx);
                }
            });
            // Capture: a release that something else stops still ends the drag.
            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                    dragging.update(cx, |dragging, _| *dragging = false);
                }
            });
        },
    )
    .w_full()
    .h(px(HEIGHT))
}
