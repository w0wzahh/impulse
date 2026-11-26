# design-lab

PoC of a design engine for GPUI: every color, shadow and size comes from a few knobs kept as JSON, so any scheme is a file, not a build. The web original is Steam-Organizer's `packages/ui` (`theme.css`).

```sh
cargo run                                   # theme.json in the working dir: the patch over a preset
LAB_KNOBS='{"surface":"glass","stage":"noisy"}' cargo run
LAB_KNOBS='{"extends":"web"}' cargo run       # keys over theme.json for this run, never saved
LAB_SHOT=out.png cargo run --features shot  # saves the first frames and quits
LAB_TWEAKS=1 LAB_LIVE=1 LAB_ART=hero.jpg    # a shot with the tweaks open, a run on, a hero picture
LAB_WALL=wall.jpg cargo run                 # a picture under everything, to judge glass
```

The gear in the title bar or Cmd+, opens the tweaks; Escape closes them. LAUNCH starts a fake run that unlocks the mods' controls.

- `theme/` - `tweak-theme`, no GPUI: `color` (OKLCH: mixes, ink, gamut), `knobs` (what the user turns, source overrides), `style` (the widgets' character: text roles, control sizes), `file` (a patch over a preset: version, extends, a bad key skipped), `resolve` (`theme.css` as one pure function, run on a change) into `theme`'s plain data; `presets/impulse.json` is today's Impulse.
- `design/` - the GPUI side: the resolved theme as tokens, gpui-component's theme, `widgets` (read only the tokens).
- `lab/` - the window: Impulse's main window (`impulse/`) or the kit's gallery (`showcase`), the tweaks in a popup, and the `document` they edit, all built from `design`.

Where it goes: `DESIGN.md`.

## Steps

1. Done: accent in OKLCH, mode, tint, surface, stage, density, radius, text scale; live tweaks, copy and paste of the JSON.
2. Renderer: on Metal, done: backdrop blur and saturate for glass and subtle, liquid glass's edge (refraction, rim), a panel's shadow only outside it. Left: the same on D3D11.
3. Done: presets (web, impulse), the widgets' style (soft, hud), font and mono, contrast, ground, lift, tint strength, colors as hex, tracking and capitals; a translucent surface's veil, frost and lens, a pop's own veil and frost.
4. Done: Impulse's main window in the lab, from the kit only; text roles per style, control heights, bars, wells, list rows, keycaps, fields, a dropdown, a stepped slider (Impulse's ticks); the tweaks in a popup.
5. The rest, in `DESIGN.md`'s order.

GPUI gaps worked around now: no radial gradient (a stage blob is a blurred shadow), no gradient border (glass's lit edge is the backdrop's rim).
