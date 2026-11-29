---
name: kit-controls-pass-props-through
description: "every tweak-ui control must accept what GPUI gives a Div (style, handlers, focus, tip), no wrappers for the consumer"
metadata:
  node_type: memory
  type: feedback
  originSessionId: dbec7fc2-7989-4933-94b5-dfd7320bf09b
  modified: 2026-11-28T22:08:29.631Z
---

Kit controls must forward everything GPUI already supports (Styled, InteractiveElement, StatefulInteractiveElement) so a consumer never wraps a control in a div to add a handler, tooltip or style. We cannot build a control for every case.

**Why:** the user said "мы же не можем все контролы создать", and asked to record flexibility in the rules.

**How to apply:** a builder holds a `root` element and declares `element!(Type, root[, stateful])` (`ui/src/widgets/forward.rs`); render uses `bare`/`dress`. New builders go into `widgets/element_tests.rs`. Rule is in `.claude/rules/tweak-ui.md`. Also run `cargo test --workspace` in debug, not only release: the fork's debug asserts (hover set twice) caught the context menu crash. See [[tweak-ui-design-system]].
