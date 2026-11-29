---
paths:
  - "poc/design-lab/**"
---

# Lab

- `poc/design-lab` is its own workspace: `lab/` (`impulse-lab`), the Impulse mock drawn from tweak-ui. It is kept as it is and keeps building; it takes no new control.
- The kit, its gallery and the GPUI fork are the sibling `tweak-ui` repository (`../tweak-ui`), with its own rules: a kit change is made there, never copied here. The lab and Impulse's root take its fork through `[patch.crates-io]` paths.
- The plugin UI's contract and Impulse's plan for the kit: `poc/design-lab/DESIGN.md`.
