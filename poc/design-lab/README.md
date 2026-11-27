# tweak-ui PoC

PoC of a design engine for GPUI: every color, shadow and size comes from a few knobs kept as JSON, so any scheme is a file, not a build. The web original is Steam-Organizer's `packages/ui` (`theme.css`).

```sh
cargo run                                   # theme.json in the working dir: the patch over a preset
LAB_KNOBS='{"surface":"glass","stage":"noisy"}' cargo run
LAB_KNOBS='{"extends":"web"}' cargo run       # keys over theme.json for this run, never saved
LAB_SHOT=out.png cargo run -p tweak-gallery --features shot  # saves the first frames and quits
STORY=form/checkbox cargo run               # opens that story; LAB_TWEAKS=0 docks the tweaks closed
LAB_LIVE=1 LAB_ART=hero.jpg                 # a shot with a run on, a hero picture
LAB_WALL=wall.jpg cargo run                 # a picture under everything, to judge glass
```

Cmd+, (the gear in Impulse's title bar, or the heading's switch) shows or hides the tweaks. LAUNCH starts a fake run that unlocks the mods' controls.

- `theme/` - `tweak-theme`, no GPUI: `color` (OKLCH: mixes, ink, gamut), `knobs` (what the user turns, source overrides), `style` (the widgets' character: text roles, control sizes), `file` (a patch over a preset: version, extends, a bad key skipped), `resolve` (`theme.css` as one pure function, run on a change) into `theme`'s plain data; `presets/impulse.json` is today's Impulse.
- `ui/` - `tweak-ui`, the kit: the resolved theme as tokens, gpui-component's theme, `widgets` (read only the tokens; folders by kind: `form/`, `menu/`, `nav/`, flat to the caller), the stage, tours.
- `gallery/` - `tweak-gallery`, the app: a tree of stories (`stories/`, one per kit control, in the kit's folders; `impulse/` is the sample Impulse window as one), the open story on a canvas, the tweaks docked at its right over the kit's `look`; all built from `tweak-ui`.

Where it goes and what is done: `DESIGN.md`.

GPUI gaps worked around now: no radial gradient (a stage blob is a blurred shadow), no gradient border (glass's lit edge is the backdrop's rim).
