---
id: a-marched-pairs-section-does-not-hold-the-edge-that-lies-on-it
kind: issue
title: A section with no closed form does not hold the conic edge that lies on it, so its pair can have two curves
status: open
opened: 2026-12-28
priority: P1
cost: M
---


`[one-way.region]` asks for one held curve for a pair of faces, over everywhere
that they can meet. Where the value lists the pair's section in closed form
(`geom_brep::PairSection::in_closed_form`), every germ of the pair rides it. Where
it does not, as for a torus and a ball off its axis, a germ inside both faces rides
the marched section, and a germ along a circle or an ellipse of one solid rides that
edge's own curve (`rides_its_edge` and `GermLane::EdgePlane`,
`crates/topo/src/boolean/join.rs`). So the pair can have a fitted spline and an
exact conic for two stretches of one curve.

**Why the edge keeps its curve.** It is exact, and a march is not: a box has no
march at all (`AtRestPolicy::ssi_lane` is `None` at every scalar but `f64`). With
every germ on the section, an elbow whose end circle lies on a ball refused over
every box, and at `f64` its circle became a spline (the review of PR 11972).

**Harm seen today:** none. No document or row is known where the two curves of one
pair meet.

**A second reading goes with the lane.** On it, an island on a cylinder wall is
closed by `chord_join::chart_island_region`, which cuts the wall by the edge's plane
again, and lays the closing between the run's two feet on the wall unrolled. So the
run's own turn round the wall says which way the closing goes, and not the chord,
whose piece its germ's direction picks (read in the code; no row holds the two to
each other). An edge that runs more than half way round the wall would show it, if
they can differ. A pair whose section is held does not ask it: its chord's own arc
closes the island (`RingClosure::Chord`).

**What to build.** The table takes the edge's own conic as an exact component of
the pair's section, for the stretch that the edge covers, chosen once for the pair.
Then the edge-plane lane goes. It is near
`a-later-operations-section-is-a-new-statement-of-a-curve-the-body-holds`, which
asks the same of an edge that both faces have.

**Done** when `GermLane::EdgePlane` is gone and the rows of
`crates/sweep/tests/a_conic_edge_keeps_its_curve_on_a_marched_pair.rs` still pass.
