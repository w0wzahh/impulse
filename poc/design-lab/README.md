# design-lab

PoC of a design engine for GPUI: every color, shadow and size comes from a few knobs kept as JSON, so any scheme is a file, not a build. The web original is Steam-Organizer's `packages/ui` (`theme.css`).

```sh
cargo run                                   # theme.json in the working dir keeps the knobs
LAB_KNOBS='{"surface":"glass","stage":"noisy"}' cargo run
LAB_SHOT=out.png cargo run --features shot  # saves the first frames and quits
```

- `design/` - the engine: `color` (OKLCH: mixes, ink, gamut), `knobs` (what the user turns), `tokens` (`theme.css` as one pure function, run on a change), `widgets` (read only the tokens).
- `lab/` - the window: a sample screen and the tweaks panel, both built from `design`.

## Steps

1. Done: accent in OKLCH, mode, tint, surface, stage, density, radius, text scale; live tweaks, copy and paste of the JSON.
2. Renderer: on Metal, done: backdrop blur and saturate for glass and subtle, liquid glass's edge (refraction, rim), a panel's shadow only outside it. Left: the same on D3D11.
3. Theme reveal, motion levels, the rest of the widgets.

GPUI gaps worked around now: no radial gradient (a stage blob is a blurred shadow), one background per element (the sheen is folded into the fill), no gradient border (glass's lit edge is the backdrop's rim).
