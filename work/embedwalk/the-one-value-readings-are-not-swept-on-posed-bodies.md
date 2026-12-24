---
id: the-one-value-readings-are-not-swept-on-posed-bodies
kind: issue
title: one_conic_read and the other one_value / one_line / one_plane readings are not swept on posed bodies, where two lifted brackets alike are not one value
status: open
opened: 2026-12-10
priority: P3
cost: M
---


Found by PR 8769 (the thin rod turned off its stored pose), whose
review asked for the class sweep it did not do.

`crates/topo/src/injective.rs` `planes_through`'s two-line arm asked
`one_line(d, e)`, which holds only where every component of both lifted
directions is one point value; turned, the rod's two seams lift to
directions a rounding wide, alike but not one value, and the arm
offered no plane (`Budget(Pairs)` at 65,527 splits). PR 8769 added the
stated arm (`stated_parallel`) and the banded one (`line_alike`).

The other readings of that shape may refuse the same way on posed
bodies, where an as-built body's point values become brackets:
`one_conic_read`, `one_plane`, `one_value`, `one_stated_conic`, and
any reading that asks two lifted enclosures to be one value. No
receipts were taken. The sweep: grep `one_value`/`one_line`/`one_plane`/
`one_conic` call sites in `injective.rs` and `clearance.rs`; for each,
build the smallest body whose as-built pose passes through it and ask
it turned and mirrored (as `a_thin_tube_turned_off_its_stored_pose_is_embedded`
does), at f64 and `Interval`.
