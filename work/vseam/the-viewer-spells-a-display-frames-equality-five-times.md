---
id: the-viewer-spells-a-display-frames-equality-five-times
kind: issue
title: the viewer spells a display frame's bit-for-bit equality in five hand-written PartialEq impls
status: open
opened: 2026-12-26
priority: P4
cost: E
---

Found by the review of `oneround/twelve-numbers`.

`geom_core::RigidMotion` has no `PartialEq`: two motions are one bit for bit
(`RigidMotion::bit_eq`) or near each other, and the caller says which. So
each viewer type that holds a display frame writes `PartialEq` by hand over
`bit_eq`: `BodiesView` and `PreviewedCopy`
(`crates/viewer/src/display.rs`), `SavedFrame`
(`crates/viewer/src/layout.rs`), `Stood` (`crates/viewer/src/session.rs`)
and `ProbeFrame` (`crates/viewer/src/session/op.rs`). A field added to one
of them has to be added to its `eq` too, which its destructuring asks for in
three of the five.

**Done when** one display-frame newtype holds that equality and the five
derive theirs.
