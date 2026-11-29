# Impulse lab

`impulse-lab`, the Impulse mock on the kit of the sibling `tweak-ui` repository (`tweak-for-me/tweak-ui`): the sample Impulse window, its tweaks popup and tours, and the old kit screen, drawn from the kit alone with Impulse's fonts and svgs. A testbed: no new control goes in it, they are the kit's gallery's.

```sh
cargo run --release                         # theme.json in the working dir is the patch over a preset
LAB_KNOBS='{"surface":"glass","stage":"noisy"}' cargo run --release   # keys over theme.json for this run, never saved
LAB_SHOT=out.png cargo run --release -p impulse-lab --features shot   # saves the first frames and quits
```

The gear in Impulse's title bar, or Cmd+, (Ctrl+, on Windows), opens the tweaks; LAUNCH starts a fake run that unlocks the mods' controls.

The kit and its GPUI fork are taken from the `tweak-ui` repository by git, pinned in `Cargo.lock`. To work on the kit alongside, clone it next to this repository (`../../../tweak-ui`) and add an uncommitted `.cargo/config.toml` that patches `tweak-theme`, `tweak-ui` and the three `gpui-pre*` crates to its paths; cargo then rewrites `Cargo.lock`, do not commit that. The plugin UI's contract and Impulse's plan for the kit: `DESIGN.md`.
