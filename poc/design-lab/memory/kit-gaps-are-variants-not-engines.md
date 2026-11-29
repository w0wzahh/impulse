---
name: kit-gaps-are-variants-not-engines
description: "when auditing what tweak-ui lacks, a gap is a kit variant over an existing GPUI/gpui-base primitive, never a missing engine"
metadata:
  node_type: memory
  type: feedback
  originSessionId: dbec7fc2-7989-4933-94b5-dfd7320bf09b
  modified: 2026-11-28T18:49:42.949Z
---

When listing what the kit lacks (for example for moving Impulse onto it), word a gap as "the kit's look or variant of X over the existing primitive", not as "X is missing". The user corrected a list that called `VirtualList` a gap: `uniform_list` and `list` are GPUI's, `VirtualList` is gpui-base's, and the shell already uses `uniform_list`; "all of it is gaps and an expansion of the components' variability" (2026-11-28).

**Why:** it keeps the work scoped to wrapping, theming and variants (small, in the kit), and stops me from proposing new engines that the reuse-first rule forbids. See [[gpui-base-has-headless-components]].

**How to apply:** before calling something missing, grep gpui, gpui-base and gpui-component for it; say which primitive it sits on and what the kit adds (look, keys, focus, a11y, motion, API shape). Explorer briefs for audits should say so too.
