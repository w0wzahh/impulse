# Design engine and UI kit

The plan the PoC tests, piece by piece, before a reusable kit is cut out of it.

## Goals

- Any look is a file: no rebuild, no code. Impulse's look today is one preset, the default; the web's is another.
- One kit for many GPUI apps; Impulse's WASM plugins draw their UI through it too.
- Speed and memory first: whatever can be done once per theme change is never done per frame.

## Theme file

Three layers, each partial, each over the one before:

1. Preset (`extends`): a built-in file, `impulse` by default.
2. Knobs: a few values that generate every token.
3. Overrides: a semantic role set by hand when a knob is not enough (`"text_1": "#F2F5EE"`).

```json
{ "extends": "impulse", "text": 16, "contrast": 1.2, "overrides": { "bg": "#1A1D19" } }
```

A missing key is the layer below; a bad value is skipped with a log, never the whole file. What is saved is the
patch the user wrote, never the resolved result: a value left out keeps following its preset. The file carries a
`version`; an older one is migrated on load, a newer one read as far as it is understood.

### Knobs

| Knob | Values | Status |
| --- | --- | --- |
| `accent` | `"#RRGGBB"` or OKLCH `l`, `c`, `h`; later `auto`: from the stage image or a game's art | PoC |
| `mode` | `dark`, `light`, `system` | PoC, no `system` |
| `contrast` | how strongly text, strokes and washes stand off the page: 1 the web's, 0.8 Impulse's, more for readability | PoC |
| `ground` | the page's lightness within its mode (OLED black to dim); every layer is a step off it | PoC |
| `lift` | how far panels stand off the page: 1 the web's cards, 0.25 Impulse's hairline panels | PoC |
| `tint` | 0 to 1: how much of the accent's hue the greys take | PoC |
| `surface` | `flat`, `subtle`, `glass` | PoC |
| `veil` | how much a translucent face's own color (`lift`'s step) covers the stage: a dim in dark, a mist in light | PoC |
| `frost` | px of blur behind a translucent face | PoC |
| `lens` | px glass bends at its edge | PoC |
| `pop_veil`, `pop_frost` | the same for what opens over the page: menus, popovers, dialogs | PoC |
| `stage` | `plain`, `clean`, `noisy`, `grid`, `image`, `video`; `animated` for blobs that drift | PoC, no image or video |
| `density` | `compact`, `comfortable`, `spacious`: paddings and gaps | PoC |
| `scale` | the whole UI's zoom, controls included | new |
| `radius` | px of the largest step | PoC |
| `text` | body px; every step scales with it | PoC |
| `font`, `mono` | families, with per-script fallbacks (Cyrillic, CJK) | PoC, no fallbacks |
| `style` | `soft` (the web), `hud` (Impulse): the widgets' character | PoC |
| `motion` | `none`, `reduced`, `full` | new |

`style` resolves to a struct (`Character`): the text roles' table, the controls' heights and captions by size, a
filled or washed pick, pills or squares, ticks for a stepped slider, a featured panel's brackets. Only `style` is in
the file for now: a field becomes patchable once it is independent of the others (a filled pick should not also
decide the switch's shape).

## Tokens

Resolution runs on a change only, in three steps, before any adapter reads the result:

1. Knobs to semantic roles: page, surfaces, text levels, strokes, accent and status colors, fonts, sizes.
2. The file's overrides replace roles. Only roles are in the file's schema.
3. Everything derived from roles: tones (hover, soft, ink), faces (fill, stroke, shadows, backdrop), the
   stage. An override therefore reaches every face that draws it.

- Widgets read tokens, never knobs or literals; control heights follow `style` and `scale`, paddings and gaps
  `density`.
- Every fill is a face or a wash. `surface` draws every face by one recipe: the chrome (bars), panels and pops are
  one material that differ only by their step off the page. A wash (hover, selected, a well, strokes, a tone's soft)
  is translucent over that material, so a field reads the same in a bar and in a card. The stage is the page, the
  same under every surface. Only a control's own mark is opaque: a solid fill, a thumb, a tick, an accent corner.
  Media is the exception: art fades into the page's color, and a control over it sits on a scrim of bounded alpha.
- Text roles are tokens, one table per style (PoC): eyebrow, meta, tag, field, hint, body, name, label, heading,
  title, display, figure; each a family (sans or mono), size, weight, case and tracking. A style names its sizes at
  its own body (HUD 14, soft 15) and `text` scales them all. A field takes a role's family and size only: the caret
  follows no case or tracking.
- Readability is checked after overrides, on the pairs of paint the kit draws (a role's text on each material it is
  allowed on, a variant's caption on its fill, hover included); a caller who repaints owns the contrast. Text over
  media (an image or video stage) needs an opaque face or a scrim of bounded alpha: no check can know a video's
  pixels.
- The theme crate knows no GPUI: its own color and size types, converted once in the adapter. Tests run without a
  window, and the same crate can emit the web's `theme.css`: one source for both.
- One snapshot is published per change; a theme change snaps. Scoped tokens, later: a subtree with its own accent
  (a game page in its art's color) resolves a second snapshot and lends it to the children it builds.

## Component model

GPUI already is the reactive layer (`Entity`, `notify`, `Render`); the kit adds conventions, not a second framework.
A view is a function of a view model: the owner's logic projects its state into plain data, the view renders it and
sends commands back, nothing else.

1. Primitives: functions that return a styled `Div` (a surface's face, a text role). Visual only; the caller
   chains anything.
2. Components: `#[derive(IntoElement)]` structs with builder props and `RenderOnce`; props are plain data, handlers
   apart. An interactive one owns its semantics: focus and focus-visible, keyboard activation, role and name for
   accessibility, all ending in the same callback as a click.
3. Views: an `Entity` that owns state (a select's open list, an input's text, a dialog, a tour).

A stateful component takes a stable id from its caller, and keeps its inner state (hover, transition) under that id,
never under its type name or position: two rows of one list must not share or swap state when reordered.

Variants are enums (`Variant`, `Role`, `Size`). Options are data the caller gives (a segmented control's labels and
the picked index), never a trait of the theme's knobs. Text editing, scrolling, tooltips and virtual lists come from
gpui-component, painted from the same tokens (its theme is set from them on each change); the kit owns what is
visible. Glyphs are the app's assets: a kit widget takes an svg path or a made `Svg`.

### Plugin UI

A plugin describes its UI as data and never paints. The schema is `sdk`'s (`ui` v1), the plugin ABI's only owner;
Impulse's host maps it to the kit's components, so the kit's props may change and the wire may not.

- A call is stateless, as every plugin call is (a fresh instance each). The host keeps a mount: its id, the last
  tree and an opaque state of bounded size. The guest answers `render(state)` with a tree and `act(state, action)`
  with a new state and tree, committed together once validated.
- A tree is bounded as `import` bounds answers (nodes, depth, text); keys are unique among siblings and scoped under
  the mount's id. A bad tree is refused whole, and the last good one stays.
- A click or an edit reaches the guest as `Action { id, value }`. The theme always applies; a plugin cannot draw
  over the app.

## Stage

- `plain`, `clean`, `noisy`, `grid`: painted from tokens, static.
- `image`: decoded and blurred once per change into a texture under a dim of the page color, never a live
  backdrop. `accent: auto` takes the accent from its palette (a 64 px thumbnail, OKLCH clusters).
- `video`: the kit owns placement, dim and a poster; the app provides the frames. On Windows `crates/video` keeps
  the decoder and the device's lifetime (NV12 through `paint_surface`). On macOS a producer asks AVFoundation for
  full-range bi-planar 4:2:0, what Metal's surface path draws, and falls back to the poster on anything else. Paused
  while the window is hidden; the poster when motion is off.
- `animated`: blobs drift, paced at 30 fps; still when motion is off.

GPUI lays out and paints the whole window each frame. A moving stage is a view of its own, a sibling of the cached
foreground under a cheap root, never inside it: a dirty view dirties its ancestors, and a cached view replays its
last paint only while none of its own is dirty. The cache saves CPU, not GPU: glass over a moving stage still blurs
every frame. So over video the faces default to opaque or a scrim; live glass over video comes only after a release
build measured it at real window sizes and panel counts.

## Tours

A tour is a view over the window that owns its input while it runs.

- Anchors: a component opts in with `.anchor(id)` and publishes its visible bounds at prepaint. The region holding the
  current target is not cached during the tour, so its bounds are this frame's; the spotlight and the tip are placed
  after it. A target not published this frame, or clipped away, is missing: its step is skipped.
- Spotlight: a box on the target's bounds, a few px larger, with an outer shadow `0 0 0 9999px` of the dim.
  `Shadow::outside` cuts the hole in the box's shape, corners included. It becomes a feather width: 1 px is today's
  crisp edge, a wider one a soft hole, as the theme says. D3D11 gets the same clip first (the same SDF in HLSL), so
  both platforms cut the same rounded hole.
- Input: the overlay blocks everything outside the hole; the tip has its own hitbox and keyboard scope (next, back,
  escape). The target takes clicks; focus comes back to where it was when the tour ends.
- Steps are data: anchor, text key, side. The tip is `anchored()` with `attach_tracked`, so it follows the target in
  the same frame.

## Motion

Controls are what moves: hover, press and focus fade; a switch's thumb and a segmented pick slide; a check draws; a
chevron turns; dialogs, popovers, toasts and the tour enter and leave.

- One policy, made in the app's adapter: the OS's reduce-motion and the user's choice, the stricter wins. It feeds
  GPUI's `set_reduce_motion` and every scheduler of ours (controls, stage, video).
- Durations and curves are tokens, scaled by the policy; `none` snaps.
- A control keeps its transitions (`from`, `to`, start) under its own id, made once. GPUI's `.hover(style)` switches
  at once, so an animated control tracks hover itself (`on_hover`). A pick that slides keeps its options' bounds of
  the last frame.
- While any transition runs, its owning view asks for one frame for all of them; a settled control costs nothing and
  allocates nothing.
- Enter and exit: GPUI's `with_animation`, and a presence wrapper that keeps an element mounted until its exit ends.
- Theme changes snap. A circular reveal, as the web's, needs the old frame as a texture: a fork change, later.

## GPUI fork

Done, Metal: `backdrop-filter` (blur, saturate, a liquid edge), drop shadows outside their box. Every platform:
`letter_spacing` and `text_transform` (uppercase), applied once per cache miss of the line layout; exact on a label,
approximate across a ligature, a wrap or a reordered script.

Next, by need:

1. D3D11: backdrops and outer shadows.
2. A radial gradient (stage blobs, now blurred shadows), a gradient border.
3. Shadows as `Arc<[BoxShadow]>`: a styled element clones a `Vec` per frame now.
4. A feathered `Shadow::outside`, an inverted backdrop (spotlight blur), the previous frame as a texture (reveal).

Each change stays small and is listed in `vendor/README.md`; a new release is copied over and the diff replayed.

## Kit layout

`tweak-ui`, a separate repository, later:

- `tweak-theme`: knobs, the file, presets, resolution. No GPUI. It also writes the web's `theme.css`: one source for
  both.
- `tweak-ui`: GPUI. The adapter (tokens as a global, gpui-component's theme, fonts, the motion policy), primitives,
  components, stage, overlays (tour, dialog, menu, toast).
- `vendor/`: the GPUI fork. gpui-kit pulls `gpui-pre` from crates.io, so each app repeats the kit's
  `[patch.crates-io]` lines.
- `lab`: this PoC as the kit's gallery: every component under every preset, a screenshot per preset in the tests.

Shortcuts of the PoC that go before the cut:

- The lab edits and saves the resolved knobs, not the user's patch: a value equal to its preset loses its
  inheritance. The patch is kept apart from the snapshot; copy, paste and save use the patch.
- Overrides need a small source value (page, text, accent, status colors) that the palette, faces and stage derive
  from: the palette is output, and resolving the faces changes it.
- `Face` and `Knobs` hold GPUI types (`Background`, `SharedString`). The theme crate keeps plain data; the adapter
  builds GPUI's once per change. Text roles already are plain data.

## Impulse

1. Preset `impulse` here matches today's look. The lab draws Impulse's main window (`shell`'s layout, sizes and
   texts, fake data) from the kit alone, to compare with the app; its gear opens the tweaks.
2. The kit is cut out; D3D11 draws backdrops and outer shadows, since Impulse ships on Windows.
3. `shell`: about 350 color constants in about 40 files become tokens; `ui/widgets` sit on the kit's components;
   `tracked()` and `to_uppercase()` become text roles.
4. `Settings` stays the one writer of the user's look. The theme patch is a `Stored` file in `client::storage::Paths`;
   the old accent preference moves into it once; the user's reduce-motion stays as a bound of the motion policy.
   `Look`, gpui-component's theme and the kit's tokens are projections of it. A preset picker in the settings; a
   user's readability file (brighter text, a lighter page, a bigger font) is a few keys over `impulse`.

## Decided

- The theme crate knows no GPUI and writes the web's `theme.css` too.
- Plugin UI is data, in `sdk`.
- The kit is `tweak-ui`.

## Open

- The web's live tweaks: the theme crate as WASM in the browser, or the static `theme.css` plus the web's own runtime.
