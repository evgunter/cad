---
id: a-tools-other-choices-say-nothing-of-themselves
kind: issue
title: the pattern, blend and boolean tools offer radio choices with no word on what each does
status: review
opened: 2026-12-23
priority: P3
cost: E
branch: ux/measure-faces
pr: 10145
---

## Finding

The assertion tool's measures say on hover what each is
(`AssertionMeasure::meaning`). The other tools' radio rows are drawn with
a plain `radio_value` and say nothing: the boolean tool's operation, the
pattern tool's layout and output (`instances`, `fused`), and the blend
tool's kind, all in `crates/viewer/src/pane/create.rs`
(`boolean_tool_ui`, `pattern_tool_ui`, `blend_tool_ui`). `instances`
against `fused` is the pair a person is least likely to guess.

The shape wanted is one sentence for each choice, on hover, by what a
person would use it for.
