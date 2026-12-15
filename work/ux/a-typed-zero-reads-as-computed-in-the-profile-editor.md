---
id: a-typed-zero-reads-as-computed-in-the-profile-editor
kind: issue
title: a profile argument typed as 0 is the canonical zero, which the profile editor's literal checks read as computed
status: open
opened: 2026-12-13
priority: P3
cost: C
---


## Finding

Swept from `new-plane-ignores-the-picked-face` (branch
`ux/draw-on-datum`), whose Properties unit picker read `computed` for
a datum's literal `0`: the gesture writes `Formula::zero`, and
`Formula::literal_value` (`crates/editor-core/src/formula.rs`) answers
`None` for it. That PR makes `props::slot_literal` take the zero as a
literal (as `Recording`'s re-measure already does, `was.is_zero()` in
`crates/editor-core/src/edit.rs`, and `mate::seat::keeps_as_written`).

A `0` typed at any slot is lowered to the same zero (`zero_at`,
`crates/editor-core/src/edit.rs`), so the other `literal_value()`
checks in the viewer read a typed `0` as computed. Unverified by
driving; each is a place to check:

- `crates/viewer/src/sketch.rs`, the held step (`if
  formula.literal_value().is_none()` replaces the argument by its
  reading) and the drag's comparison of old and new literals;
- `crates/viewer/src/drafts.rs`, the arguments a reshaped step drops
  (`formula.literal_value().is_none() && !has.contains(arg)`), which
  may report a typed `0` as a dropped computed argument.

The likely repair is one predicate ("a lone literal, the zero
included") beside `literal_value`, asked by all of them.
The same predicate is spelled by hand three times today: the
re-measure in `Recording` (`was.is_zero()` then `literal_value()`,
`crates/editor-core/src/edit.rs`), `mate::seat::keeps_as_written`
(`written.is_zero() || written.literal_value().is_some()`,
`crates/editor-core/src/mate/seat.rs`), and `props::slot_literal`
(`crates/viewer/src/props.rs`, from PR 9164).
