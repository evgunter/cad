---
id: a-lofts-stations-and-section-order-cannot-be-edited-in-the-viewer
kind: issue
title: viewer: a loft's station moves and section order cannot be edited after its commit
status: open
opened: 2026-12-04
priority: P2
cost: M
---


Found closing `the-viewer-cannot-author-a-loft` (PR 8225). The loft
tool commits each later section with one slide along the first
section's z (`combine::loft_op`), and the Properties slot rows edit
those slides' and the degree's numbers (`SlotId::StationSlide`,
`SlotId::VDegree`). What no viewer gesture can do afterwards is change
a station's SHAPE (add an x/y slide or a spin, `StationMove::Spin`),
or add, drop or reorder sections: each is `DocEdit::SetLoftSections`
(`crates/editor-core/src/edit.rs`), which the viewer never issues
(`grep SetLoftSections crates/viewer/src` finds nothing). Today a loft
whose sections must turn or shift sideways is authored in Python.

Nor can an existing section be pointed at another profile. The
kernel has the door: `DocEdit::SetMembers` on a loft re-reads every
section, the count kept (`crates/editor-core/src/edit.rs`, its
`Node::Loft` arm). The viewer issues `SetMembers` only to drop a
`⊔` seat (`session.rs`, `drop_seats`), never on a loft.

**A later section drawn on a face.** Only the first section may be a
profile drawn on a face (one with a frame): `wire_loft`
(`crates/editor-core/src/eval/wire.rs`, the `k > 0 &&
value.frame.is_some()` refusal) refuses a later one as a drawn
profile, because each later section's plane is the first's carried by
its station. The tool's prompt says so (`pane::create::LOFT_PICKS`),
but the tool still seats such a pick and the refusal lands at
evaluation on the loft's badge. A loft through two faces' profiles
would want either a station derived from the drawn frame or a tool
that refuses the pick; either is a design question, not a typo.
