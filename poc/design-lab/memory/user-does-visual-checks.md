---
name: user-does-visual-checks
description: "The user verifies the look of kit controls themselves; don't spend effort on screenshot hunting"
metadata:
  node_type: memory
  type: feedback
  originSessionId: dbec7fc2-7989-4933-94b5-dfd7320bf09b
  modified: 2026-11-27T19:03:40.985Z
---

For UI kit controls in `poc/design-lab`, the user checks the visuals themselves. Don't take, crop and inspect screenshots to verify how a control looks, and don't add temporary hacks (taller window, forced states) just to capture a shot.

**Why:** user (2026-11-27): too much effort went into visual verification.

**How to apply:** verify with build, clippy and tests; for a pure refactor, at most the one scripted reference compare (`/tmp/lab-shots/compare.sh`, expect 0 px). Then tell the user what to look at. See [[tweak-ui-design-system]], [[lab-is-a-playground]].
