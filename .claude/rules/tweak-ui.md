---
paths:
  - "poc/design-lab/**"
---

# tweak-ui kit

- `poc/design-lab` is its own workspace: `theme/` (no GPUI), `ui/` (the kit: tokens, widgets, stage, tours, `look`), `gallery/` (the kit's storybook; self-contained, names nothing of Impulse, goes with the kit to its own repository) and `lab/` (the Impulse mock: kept as it is, keeps building, takes no new control). Plan and decisions: `poc/design-lab/DESIGN.md`.
- Every kit control gets a gallery story made of kit controls only: a missing control is a kit gap, not a div in a story. The user judges the look; verify with build, clippy and tests, and a pure refactor with the story's canvas against a shot from before.
- Reuse first. Before building or growing a control, look in gpui-base (`gpui_kit::base`: Base UI's headless components, `Positioner`, `TooltipOverlay`, `Popover`, `Dialog`, `Toast`, `Select`, `Slider`, `Progress`, focus trap, the Motion engine) and in gpui-component. Never rebuild what they do. When a control needs the advanced behavior (a slider's range, log scale and touch; a progress's indeterminate state; a select's combobox accessibility; a dialog's focus trap; a transition or a spring), move it onto theirs; do not grow ours.
- Three layers. Behavior is the gpui-base primitive: activation, keys, focus, state, accessibility, presence, placement, timing. Look and API are the kit's: a function or a builder that keeps its public shape when it moves onto a primitive, its tokens given through `.styles(..)` and `Styled`. Policy is the kit's: the focus ring on keyboard focus only (`control::ring`), the press hook for tours (`Press`, `anchor::pressing`), arrow keys where a primitive has none (`roving`), the motion tokens, the pop's material and nose.
- Do not adopt gpui-base's `Root`. Host what a primitive needs in the kit (`TipLayer`, `Dialogs`), and route a focus trap through `active_focus_trap` in the kit's Tab handler. A dialog is opened as a command on the window's `Dialogs`, never declared in a tree.
- A control composes like an element: a function returns a `Div` or a `Stateful<Div>`, a builder takes `Styled` on its root, one over a primitive is also interactive (`.tip(..)`, `on_hover`). Its own state styles win over the caller's. A look-only sample, with no press, is no tab stop and takes no click's focus.
- A control has an accessible role and a required name; a glyph it draws is a prop over a stock path; `.disabled(..)` gates its press and its focus and is read as disabled.
- A popup over an element states a preferred `Side` and is flipped and shifted to fit, by gpui-base's `Positioner` through `place::beside`, never `anchored`; a popover is `popover(..)` on gpui-base's `PopoverState`; a tooltip is `.tip(tip(..))` through a `TipLayer`, timed by `TooltipDefaults`.
- Motion is a policy (durations, easings, springs, the user's level, reduced motion) over gpui-base's engine, never an engine of the kit's: a control animates through `motion::{fade, slide, fade_in, slide_in}`, never `with_animation` or a timer of its own.
- Rows of a panel go through `rows()`, the text through the `Text` roles, every color and size through `tokens(cx)`.
