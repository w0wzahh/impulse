---
name: gpui-base-has-headless-components
description: "gpui-base (under gpui-kit) already has unstyled components and a motion engine: check it before building any kit control"
metadata:
  node_type: memory
  type: reference
  originSessionId: dbec7fc2-7989-4933-94b5-dfd7320bf09b
  modified: 2026-11-27T22:18:34.494Z
---

`gpui_kit::base` (crate gpui-base 0.9.1, source in `~/.cargo/registry/src/*/gpui-base-0.9.1/src`) is a Base UI port: headless Checkbox, Switch, Radio, Toggle, Tabs, Slider, Select, Combobox, Collapsible, Accordion, Progress, Popover, Dialog, AlertDialog, Sheet, Toast, HoverCard, Toolbar, Tree, Table, Pagination, Calendar, ColorPicker, `TooltipOverlay`, `Positioner` (preferred side, flip, clamp), focus trap, VirtualList, and a Motion engine (`Transition`, `spring`, `Presence`, `MotionReveal`, `Sequence`, `Stagger`, `Keyframes`, `Easing`, OS reduced-motion in `App::reduce_motion`).

**Why:** I built the tooltip's timing, then found `TooltipOverlay` and `Positioner` in it; the user asked to check for more such cases (2026-11-28).

**How to apply:** the reuse-first rule is written in `.claude/rules/tweak-ui.md` (user asked for it, 2026-11-28: keep our visuals and design system, reuse their primitives including Motion, and do not reinvent the advanced ones such as the slider's range or the progress's indeterminate state). before a new kit control or Motion work, grep gpui-base for it and build the kit's look and conventions (`control`, tokens, nose) on top; mind that the kit's `control`/roving keys are not theirs (their tabs and toggle group have no arrows). The map is in DESIGN.md "gpui-base". Related: [[tweak-ui-design-system]], [[gallery-and-lab-split]].
