# tweak-ui PoC

PoC of a design engine for GPUI: every color, shadow and size comes from a few knobs kept as JSON, so any scheme is a file, not a build. The web original is Steam-Organizer's `packages/ui` (`theme.css`).

```sh
cargo run --release                         # the gallery: theme.json in the working dir is the patch over a preset
STORY=form/checkbox cargo run --release     # opens that story; LAB_TWEAKS=0 docks the tweaks closed
LAB_KNOBS='{"surface":"glass","stage":"noisy"}' cargo run --release   # keys over theme.json for this run, never saved
cargo run --release -p impulse-lab          # the Impulse mock
LAB_SHOT=out.png cargo run --release -p tweak-gallery --features shot   # saves the first frames and quits
```

In the gallery Cmd+, (or the heading's switch) shows or hides the tweaks. In the lab the gear in Impulse's title bar or Cmd+, opens them; LAUNCH starts a fake run that unlocks the mods' controls.

- `theme/` - `tweak-theme`, no GPUI: `color` (OKLCH: mixes, ink, gamut), `knobs` (what the user turns, source overrides), `style` (the widgets' character: text roles, control sizes), `file` (a patch over a preset: version, extends, a bad key skipped), `resolve` (`theme.css` as one pure function, run on a change) into `theme`'s plain data; `presets/impulse.json` is today's Impulse.
- `ui/` - `tweak-ui`, the kit: the resolved theme as tokens, gpui-component's theme, `widgets` (read only the tokens; folders by kind: `form/`, `menu/`, `nav/`, flat to the caller), the stage, tours.
- `gallery/` - `tweak-gallery`, the kit's storybook, self-contained (its own fonts, stock icons): a tree of stories (`stories/`, one per kit control, in the kit's folders), the open story on a canvas, the tweaks docked at its right over the kit's `look`. Goes with the kit to its own repository.
- `lab/` - `impulse-lab`, the Impulse mock: the sample Impulse window, its tweaks popup and tours, and the old kit screen; Impulse's fonts and svgs. A testbed that stays here: no new control goes in it, they are the gallery's.

macOS and Windows only for now: the fork patches GPUI's Apple and Windows renderers, not the Linux one, and `LAB_SHOT` captures on macOS and Windows. Where it goes and what is done: `DESIGN.md`.

GPUI gaps worked around now: no radial gradient (a stage blob is a blurred shadow), no gradient border (glass's lit edge is the backdrop's rim).
