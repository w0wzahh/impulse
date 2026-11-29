---
name: gallery-and-lab-split
description: "poc/design-lab has two apps: gallery (the kit's storybook, goes to the tweak-ui repo) and lab (the Impulse mock, frozen)"
metadata:
  node_type: memory
  type: project
  originSessionId: dbec7fc2-7989-4933-94b5-dfd7320bf09b
  modified: 2026-11-27T21:15:09.839Z
---

`poc/design-lab` is a virtual workspace: `theme/`, `ui/`, `gallery/` (`tweak-gallery`) and `lab/` (`impulse-lab`).

- `gallery/` is the kit's storybook: sidebar tree of stories, canvas, tweaks docked at the right. It is self-contained (own OFL fonts, gpui-kit stock icons, own macOS video decoder), names nothing of Impulse, and moves to the `tweak-ui` repo with `theme/`, `ui/`, `vendor/`. Every new kit control gets a story there, built from kit controls only.
- `lab/` is the Impulse mock, kept as it was (Impulse window, tweaks popup, tours, old Kit screen). It stays in the Impulse repo. No new controls go in it.
- The tweaks panel and the video decoder are copied in both apps, not shared (user: two consumers, the mock goes soon).

**Why:** user (2026-11-27) wants the kit's components separable from the Impulse polygon; I first made Impulse a story inside the gallery and was corrected.

**How to apply:** new controls and their variants go to `gallery/src/stories/<kit folder>/`; touch `lab/` only to keep it building. Visual checks stay the user's, see [[user-does-visual-checks]]. Related: [[tweak-ui-design-system]], [[lab-is-a-playground]].
