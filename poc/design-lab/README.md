# Impulse lab

`impulse-lab`, the Impulse mock on the kit of the sibling `tweak-ui` repository (`../../../tweak-ui`): the sample Impulse window, its tweaks popup and tours, and the old kit screen, drawn from the kit alone with Impulse's fonts and svgs. A testbed: no new control goes in it, they are the kit's gallery's.

```sh
cargo run --release                         # theme.json in the working dir is the patch over a preset
LAB_KNOBS='{"surface":"glass","stage":"noisy"}' cargo run --release   # keys over theme.json for this run, never saved
LAB_SHOT=out.png cargo run --release -p impulse-lab --features shot   # saves the first frames and quits
```

The gear in Impulse's title bar, or Cmd+, (Ctrl+, on Windows), opens the tweaks; LAUNCH starts a fake run that unlocks the mods' controls.

It needs `tweak-ui` checked out beside this repository: its kit by path, its GPUI fork by the `[patch.crates-io]` lines. The plugin UI's contract and Impulse's plan for the kit: `DESIGN.md`.
