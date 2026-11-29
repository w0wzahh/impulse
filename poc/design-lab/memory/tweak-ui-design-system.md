---
name: tweak-ui-design-system
description: "The planned reusable GPUI UI kit \"tweak-ui\" and its decisions; the plan lives on branch poc/design-engine"
metadata:
  node_type: memory
  type: project
  originSessionId: dbec7fc2-7989-4933-94b5-dfd7320bf09b
  modified: 2026-11-25T23:04:51.258Z
---

The user is building a themable design system for GPUI, to be cut out as a separate repo `tweak-ui` and reused across many of their GPUI apps (Impulse first; WASM plugins draw UI through it). The plan is `poc/design-lab/DESIGN.md` on branch `poc/design-engine` (not on master as of 2026-11-26).

Decided by the user (2026-11-26): kit name `tweak-ui`; the theme crate knows no GPUI and also generates the web's `theme.css` (their web DS is Steam-Organizer `packages/ui`); plugin UI is declarative data in `sdk`; views are fn(view model); Impulse's current HUD look stays the default preset (`impulse`), with `soft` (web) as another style.

**Why:** they want any look as a file without rebuild, and one kit for many projects with a vendored GPUI fork synced from upstream.

**How to apply:** check DESIGN.md before kit, theme, motion or tour work. Control animations (hover, press, thumbs, segmented slide) matter to them; theme-change animation does not. Tours need rounded holes on both Metal and D3D11 (feathered `Shadow::outside`), not four rectangles.
