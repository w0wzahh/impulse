//! Roving focus: a collection is one tab stop; keys move the focus within it.

use gpui_kit::{App, ElementId, FocusHandle, Window};

/// A focus handle per item, kept under the collection's `id` and the item's own, so a reordered item keeps its focus.
/// The tab stop is the item focused, else `rest`: Tab leaves from where the keys moved, and comes back to `rest`.
pub(super) fn stops(
    id: ElementId,
    items: impl IntoIterator<Item = ElementId>,
    rest: Option<usize>,
    window: &mut Window,
    cx: &mut App,
) -> Vec<FocusHandle> {
    let handles: Vec<FocusHandle> = window.with_id(id, |window| {
        items.into_iter().map(|item| window.use_keyed_state(item, cx, |_, cx| cx.focus_handle()).read(cx).clone()).collect()
    });
    let stop = rest.map(|rest| handles.iter().position(|handle| handle.is_focused(window)).unwrap_or(rest));
    handles.into_iter().enumerate().map(|(at, handle)| handle.tab_stop(Some(at) == stop)).collect()
}

/// The item `key` moves the focus to from the focused one: an arrow to a neighbor, Home and End to the ends.
pub(super) fn moved(handles: &[FocusHandle], key: &str, window: &Window) -> Option<usize> {
    let at = handles.iter().position(|handle| handle.is_focused(window))?;
    let last = handles.len() - 1;
    let to = match key {
        "left" | "up" => at.checked_sub(1)?,
        "right" | "down" => at + 1,
        "home" => 0,
        "end" => last,
        _ => return None,
    };
    (to != at && to <= last).then_some(to)
}
