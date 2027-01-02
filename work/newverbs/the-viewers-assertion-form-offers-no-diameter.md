---
id: the-viewers-assertion-form-offers-no-diameter
kind: issue
title: The viewer's assertion form cannot assert the diameter of a hole or a shank
status: open
opened: 2026-12-27
priority: P2
cost: E
---

`diameter` is one of a document's measures (`crates/editor-core/src/measure.rs`,
`MeasurePrimitive::Diameter`) and an assertion over it is shown like any other.
The form that writes an assertion offers a clearance, a gap, a distance and a
count of solids (`crates/viewer/src/combine.rs`, `AssertionMeasure`), so a
diameter is asserted from Rust or Python and not from the viewer.

What it takes: a choice in that form with one seat, a round face or a circular
edge, as `Solids` has one seat for a body.

Read on 2027-01-02, and more than the choice alone:

- **An edge has no seat.** `AssertionTool`'s picks (`AssertedPick`) are a
  body, a face or a minted reference, and the tool's pick kinds let no edge
  through, so a circular edge needs a seat kind, its highlight and its words
  (`AssertedKind`, `crates/viewer/src/seats.rs`).
- **One seat is one op today**, `SessionOp::AssertSolids`, which seats a body.
  A diameter wants an op beside it, or that one to carry its measure, in each
  match over the ops (`crates/viewer/src/session/op.rs`) and in the rosters of
  `crates/viewer/tests/gesture_table.rs` and `node_labels.rs`.
- **A bound of contact says nothing of a diameter**, which is never negative.
  The form would do better to start at the diameter as it is measured.

A round face alone is the smaller half and covers a hole and a shank.
