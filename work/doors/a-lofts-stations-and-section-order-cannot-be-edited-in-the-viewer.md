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
