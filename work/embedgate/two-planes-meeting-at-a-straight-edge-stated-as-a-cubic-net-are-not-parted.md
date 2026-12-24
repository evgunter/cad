---
id: two-planes-meeting-at-a-straight-edge-stated-as-a-cubic-net-are-not-parted
kind: issue
title: Two planes that meet along a straight edge stored as a cubic net are refused Departure at rest, so a prism with such edges does not finish on the gate
status: open
opened: 2026-12-23
---

## Finding

`topo boolean::reduce::planar_lane_rows::a_cubic_prism_crossing_a_face_half_a_band_over_its_trim_edge_builds` (`crates/topo/src/boolean/planar_lane_rows.rs`) is new on main (`3fe8c0fdf3`), green there, and red on the gate since it took main `7f0c81b154` (PR 10038).

The operand does not finish, before any boolean runs. It is a triangular prism of planes whose two long edges are straight, each stored as a cubic net over its chord (`prism_over_a_trim_edge`, `cubic`). The at-rest gate refuses it:

`EmbeddingUncertified { refusal: Uncertified { a: 1v1, b: 3v1, shared: Edge(7v1), arm: Departure }, width: Cell }`

**It is the engine's gap and not the merge's.** Main's own `clearance::embedded`, asked of the same body at `7f0c81b154`, gives the same refusal at the same edge, after 35 s in a debug build beside other tests. Main never asks it, since no gate there does. The same prism with its edges stored as lines (`a_prism_crossing_a_face_half_a_band_over_its_trim_edge_builds`) finishes.

**A second test, by the same cause** (2026-12-23, `embedgate/merge-main-3`, default ε): `a_cubic_prism_whose_run_is_not_read_says_why_and_blames_no_operand`, in the same file and new on main. Its operand is refused the same way, at the same edge.

The refusal is the same at 1e-12. At 1e-6 the test gives no answer in 40 minutes.

The body is valid: two planes that meet at a plain angle along one straight edge.

## Not known

Which reading declines. A plane reads a rim's kind off its carrier (`injective::is_curved`), so a net is read as a curve whatever its shape. A lead, not traced.
