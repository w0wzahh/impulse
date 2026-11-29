---
name: lab-is-a-playground
description: "In design-lab the UI kit is the product; the lab app is only a testbed, so skip obvious app features"
metadata:
  node_type: memory
  type: feedback
  originSessionId: dbec7fc2-7989-4933-94b5-dfd7320bf09b
  modified: 2026-11-27T16:45:49.705Z
---

Don't build app-level features in `poc/design-lab` when how to do them is already clear (help screen with search, stored finished tours, and the like). Spend the effort on the UI kit.

**Why:** user (2026-11-27): the kit is what is being built, the app is just a polygon; those features belong to Impulse itself.

**How to apply:** when listing what is left after a kit feature, don't present app-side pieces as gaps; mention one only if it exposes a kit limit. See [[tweak-ui-design-system]].
