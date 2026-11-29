---
name: gallery-and-lab-split
description: "The kit, gallery and GPUI fork moved to the sibling tweak-ui repo (2026-11-29); the lab stays here, frozen"
metadata:
  type: project
---

The kit (`tweak-theme`, `tweak-ui`), its storybook (`tweak-gallery`) and the GPUI fork (`vendor/`) live in the sibling repository `D:\Repositories\pet\tweak-ui` since 2026-11-29 (fresh history; the PoC's commits stay on `poc/design-engine`). `poc/design-lab` holds only `lab/` (`impulse-lab`, the Impulse mock), which takes the kit by path; Impulse's root `[patch.crates-io]` points at `../tweak-ui/vendor`. The default preset `impulse` was renamed `hud` at the cut.

**Why:** user (2026-11-27, 2026-11-29) wants the kit reusable across projects; the mock is a testbed that goes when Impulse takes the kit.

**How to apply:** a kit or fork change is made in tweak-ui, then the lab is built here to test it; touch `lab/` only to keep it building. Impulse (and its CI) needs tweak-ui checked out beside it until the repo is pushed. Related: [[lab-is-a-playground]].
