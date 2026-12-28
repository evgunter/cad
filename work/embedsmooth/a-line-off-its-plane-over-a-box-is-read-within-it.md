---
id: a-line-off-its-plane-over-a-box-is-read-within-it
kind: issue
title: A line that lies off its plane over a box is read as lying on it, where the box ends at the touch
status: closed
priority: P0
cost: E
opened: 2026-12-24
closed: 2026-12-24
---

Found by the review of `embedsmooth/wide-touch`, in the same door's other user, and run on main at 6b823f46485.

**What is read.** `crate::within_band::read` of a line parallel to a plane at height `h`, at `Sym<Interval>` with `h` a parameter over `[-1e-4, 0]`, at the default ε: `Within`, though the line lies up to 1e-4 below the plane. Over `[0, 1e-4]` the two agree, and it should not be (not run on main apart).

**Why.** Limb 2's margin is minted by `Decide::free_identity` (`crates/geom-brep/src/edge_nurbs.rs`, `identity_bracket`): its number is the measured bound `[0, 1e-4]` on the distance, and its node is the signed residual, which is `h` once the free parameter cancels. The read door (`crates/geom-core/src/sym/read.rs`) takes a number and its node for two enclosures of one real, and meets `[0, 1e-4]` with `[-1e-4, 0]`: `[0, 0]`, a measured zero. It declined only where the free parameter survived in the form.

**Who consumes it.** Every reader of an analytic carrier against an analytic face: the edge certificate (`analytic_edge_limbs`, `analytic_rung3`), the tangent witness (`tangent_witness_limb`) and the pose reading (`curve_face/pose.rs`, `within`). Not run through a whole body.

**Since.** The read door (7b5aaea7022, 2026-12-06; on main by PR 8459, 2026-12-19). By reading the history, not by running it.

## Closed

A value from `Decide::free_identity`, and every value computed from one, is marked (`Sym::apart`, `crates/geom-core/src/sym/scalar.rs`), and no reader of the node's enclosure is handed it: the read door, the point reading, the check on a proven zero and the contradiction instrument all read the mark. Past its number, a proven zero is its one answer. Pinned by `a_line_off_its_plane_over_a_box_ending_on_it_is_not_read_within` (`crates/geom-brep/src/within_band/rows.rs`) and `a_free_identitys_bound_is_met_with_no_enclosure_of_its_expression` (`crates/geom-core/tests/sym_contradiction_instrument_rows.rs`).
