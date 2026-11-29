# Impulse on tweak-ui

The kit, its gallery and the GPUI fork are the sibling `tweak-ui` repository (`../../../tweak-ui`, its `DESIGN.md`).
What stays here: the lab, the plugin UI's contract and Impulse's plan for the kit.

## Lab

`lab/` (`impulse-lab`) is the Impulse mock and stays in this repository: Impulse's window drawn from the kit, its tweaks
popup, its tours (the use cases and the onboarding) and the old kit screen. It copies the gallery's dock
rather than share it: two consumers of the kit, and the mock goes when Impulse takes the kit. No new control is added
to it; a control of the kit is the gallery's.

## Plugin UI

A plugin describes its UI as data and never paints. The schema is `sdk`'s (`ui` v1), the plugin ABI's only owner;
Impulse's host maps it to the kit's components, so the kit's props may change and the wire may not.

- A call is stateless, as every plugin call is (a fresh instance each). The host keeps a mount: its id, the last
  tree and an opaque state of bounded size. The guest answers `render(state)` with a tree and `act(state, action)`
  with a new state and tree, committed together once validated.
- A tree is bounded as `import` bounds answers (nodes, depth, text); keys are unique among siblings and scoped under
  the mount's id. A bad tree is refused whole, and the last good one stays.
- A click or an edit reaches the guest as `Action { id, value }`. The theme always applies; a plugin cannot draw
  over the app.

## Impulse

1. Preset `impulse` here matches today's look. The lab draws Impulse's main window (`shell`'s layout, sizes and
   texts, fake data) from the kit alone, to compare with the app; its gear opens the tweaks.
2. The kit is cut out.
3. `shell`: about 350 color constants in about 40 files become tokens; `ui/widgets` sit on the kit's components;
   `tracked()` and `to_uppercase()` become text roles.
4. `Settings` stays the one writer of the user's look. The theme patch is a `Stored` file in `client::storage::Paths`;
   the old accent preference moves into it once; the user's reduce-motion stays as a bound of the motion policy.
   `Look`, gpui-component's theme and the kit's tokens are projections of it. A preset picker in the settings; a
   user's readability file (brighter text, a lighter page, a bigger font) is a few keys over `impulse`.

### Audit of `crates/shell` against the kit (four explorers, 2026-11-28; counts are theirs)

- Replaces in place: `button` (46 sites), `icon_button` (19), `switch` (12), `segmented` (8), `list_row` (12), `badge`, `tip` (12,
  through one `TipLayer`), `dialog` (9), `dropdown` (5), `brackets`, `tracked()` (27) and `.to_uppercase()` (19) by `Text`
  roles. The shell has no Tab handler and no focus ring: `navigable` and `bind_keys` on `Root` bring both.
- Stays in the shell: `Texts` and the keys, art, assets, the map's canvas, the overlay's Win32 windows, the plugin
  fields' mapping; `flash_button` and `notice` as composites over `button` and `panel`.
- Blocking gaps of the kit, 1 to 4 done:
  1. English literals: `Words` (`set_words`), the cells of a HUD `switch` and the names of a `number_input`'s steppers, English
     until the app sets its own; the shell's checks forbid literal captions and the pseudo-locale would leak them.
  2. A dialog that Escape and the scrim do not close (`Disclaimer`): `dialog(..).persistent()`.
  3. A popover opened from outside: `.open(..)` and `.on_open_change(..)`; and `Dialogs::any_open`, `DialogHandle::is_open`.
  4. `Press::on_press_unless(disabled, handler)` on a button or any stateful element: no press, no stop, no hover, dimmed, and
     read as disabled (the fork's `aria_disabled`).
  5. A context menu at a point (the collections' right click), done: `context_menu`; 6. vertical `Tabs` with a badge
     (the settings' rail), done: `.vertical()` and `.badge(at, description, badge)`; 7. per-script fonts, done: the `fallbacks` knob reaches
     every `Text` role and every field (`Tokens::fallbacks`), and a window's root takes `tokens(cx).ui_font()` for the text
     no role styles. What stays the app's: loading its bundled families, and swapping the primary `font` for a language
     (Exo 2 for Cyrillic) if it wants that over the chain; 8. D3D11, done: backdrop,
     outer shadow (the tour's spotlight), nose. Impulse's own preset (flat, radius 0) needs no backdrop.
- Needed, all of them the kit's look and variants over what exists, none an engine (`uniform_list` and `list` are GPUI's,
  `VirtualList` gpui-base's, and the shell already uses `uniform_list`): a per-window material without a backdrop for the HUD
  and the glance (a transparent root, no stage; it meets the backdrop); `Sheet`, `HoverCard` and
  gpui-base's `SelectableText` for a plain label (no surface of Impulse's asks for them yet).
  Done: `long_list` (a `ListBox` over gpui's `uniform_list`: one tab stop, an active row moved by Up, Down, Home and End and
  kept in view, a press, Enter and Space pick through one `on_pick`, rows made only for what is in view and full width), `markdown` (gpui-component's `TextView` on the
  Body role, headings from the roles above it, links in the accent, selectable, links the caller's), `popover_at(name, id, target_rect, content)` (a popover for a rect its caller measured, as a map pin's: open only as
  its owner says, it follows the rect each frame), an editable `Dropdown` trigger (`.editable(field_focus)`: the field is the tab stop, a press in it never opens the
  list, Down and Up in it do, the focus goes back to it; a current option out of range is none, the list opens on its
  first), a field that drives a list (`drives` over a `ListBox::driven`: Up and Down move the active row ahead of the caret, wrapping, the list's scroll following; Enter is the field's own),
  `toolbar`, a dialog card's scrolling body and cross (`closable`) and `Dialog::on_confirm`, a collapsible's trailing controls, `Toast` (gpui-base's `ToastManager` and `ToastStack`; the timing follows the
  motion level, the focus goes back where it was on a press that takes a toast away), the truncation tip (`clipped`, `keycap`), the roles `Lead` (16), `Headline` (24)
  and `Code` (lowercase mono; 13 is `Hint`), the palette's `sunken` (`well`) and `series` (8 colors), `progress` in parts and
  waiting.
- Seams: `Dialogs` and `TipLayer` mount at `Root`, outside the cached `Page`; a token change is `refresh_windows`.
  Settings stays the one writer: a `theme.json` in `client::storage::Paths`, the accent moved once into a patch over
  `impulse`, the reduce-motion pref kept (the kit's motion already takes the stricter). The kit as a crate adds rows to
  `GRAPH` and the GPUI list, `architecture.md`, `CLAUDE.md` and the journal's `OURS`; as a repository, none. Both pin
  `gpui-kit =0.11.0` and the same vendor patches.
- Colors: 353 uses of 26 constants, 444 helper calls, 38 hex. The seven greys fall to four text levels. No token:
  `STATUSBAR`, `AVATAR`, the QR's fixed black and white, the map's own colors (`SUNKEN` is `sunken`, the storage bar's
  8 colors are `series`).
  Control heights (button 26, action 38, segmented 26 and 28, switch 24) become `character.controls`, so rows shift.
- Cost: no blur on the map's chips, the pin card over a video or the HUD's docks (a drag notifies per move); the `Hud` is
  not cached. `LIVE`'s `with_animation` becomes a kit motion.


## Later

- Performance:
  - Impulse's sheet rows as parts, in `crates/shell` (the pane's hover is 0.73 ms, the most of any part).
