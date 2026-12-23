---
id: a-typed-zero-reads-as-computed-in-the-profile-editor
kind: issue
title: a profile argument typed as 0 is the canonical zero, which the profile editor's literal checks read as computed
status: closed
opened: 2026-12-13
closed: 2026-12-23
pr: 10058
branch: ux/typed-zero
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

## Closed (2026-12-23)

`Formula::literal_or_zero`, beside `literal_value`, answers the number
of a lone literal with the zero included, and every place that asks
"a number or an expression" asks it. Driven on a triangle whose zeros
are the constant (a `0` typed in the editor's own field is `0 m`, a
literal, which is `a-template-zero-is-written-as-a-typed-literal`):

- `HeldStep::written`: a real defect. A zero dragged in its field
  snapped back when let go, without a word.
- `ProfileEdit::dropped_drivers`: a real defect. A corner re-aimed at
  the start was refused with "target y is driven by an expression".
- `ProfileEdit::authored_unit`: a real defect. In a profile in `mm` the
  zeros counted as metres, so a new circle's numbers came out in metres.
- `HeldStep::step`, `ProfileEdit::unread_drivers` and the words of a
  step shown as written: no harm seen, since each had a reading to fall
  back on.

`(0)` typed in a field was refused as "a count expression"; the draft
now holds it as the zero that the slot will hold.
