---
id: the-census-reads-whether-two-planar-faces-interiors-meet-beside-the-outline-rule
kind: issue
title: Three readers certify whether two coplanar faces' interiors meet: planar_interiors_meet, arc_interiors_meet and outline_apart
status: open
opened: 2026-12-23
priority: P1
cost: M
design: true
refs: [a-shared-chart-areas-sign-is-undecided-at-a-sixteenth-of-the-tolerance-where-main-certifies]
---

Three readers certify one fact, whether two coplanar faces' interiors are
disjoint, and all are live:

- `census::planar_interiors_meet` (`crates/topo/src/census.rs`), on world
  faces: no vertex of either inside the other, no proper crossing, and no
  material shared by the two cones at a boundary touch.
- `geom_brep::outline_apart::interiors` (`crates/geom-brep/src/outline_apart.rs`), on
  oriented segments in a chart: every piece of either outline outside the
  other, or shared and walked the opposite way. The region door reads it.
- `census::arc_interiors_meet` (`crates/topo/src/census.rs`), on every
  edge's pieces between its meetings with the other boundary. It is the same
  rule as the second, with holes and arcs, so it is the closest to it.

The second takes no region or census type, so the census can ask it. What
it lacks for that:

- **Holes.** It reads outlines alone, and answers `Meet` for a region
  standing in the other's hole. The census's rules read every loop.
- **Facing.** The census reads pairs facing one way or against each other;
  the outline rule takes two outlines already walked interior on the left.
- **A chart.** The census reads world points.
- **Arcs.** Its edges are segments.

**They differ where a pair is undecided, and that decides the fold.** The
census's two readers climb `Answering::Any`: one meeting answers past a
probe that no reading decides. The outline rule refuses there. A crossing
proves a point and not a width, so a needle thinner than the band can cross
the other face and hide a lap elsewhere
(`chart_region`'s `lane_rows::a_needle_hides_no_lap_of_some_member`). By that
argument the final state is the outline rule's for all three. It changes what
the census answers in the band, so this row is a design question first.

**Decided twice on one pair.** Where the region door proves two faces apart
and touching it refuses `TouchingBoundary`, whose words say the area is not
decidable, and `census::same_side_overlap` then decides the same fact by the
census's own rule.

**Decided 2026-12-23 (BOXFINISH orchestrator): in this unit a proven touch
answers `ChartOverlap::Empty`.** The interiors are proved disjoint, so "no
shared area" is true and "not decidable" is not, and "stale" is the right
word for a patch declared where none can be. It changes what a user is told
of a declared patch on such a pair (`tests/m9_c1_rest_face_rung.rs`,
`pair_declined`), so it lands here, where all three readers say the same,
and not in PR 10004.

**A touch refused beside an escalation.** Where the witness declines past a
trial point read in band, the region door records that escalation and refuses
`TouchingBoundary` (17 of 1,800 random pairs, PR 10004's second review). The
truth is `Escalated`. Saying so was built and taken out: `same_side_overlap`
asks the faces' own reading past a touch and not past an escalation, so two
definite findings of an overlap became undecidable ones
(`coincident_line_wedges::a_prism_leaning_into_a_brick_refuses_the_axis_beside_its_caps`,
`census::tests::a_transverse_declared_pair_holds_no_crossing_its_edges_hug`).
With one reader there is no second reading to lose.

**Which reading follows which report** is spelled in
`chart_region::shared_area` as guards on its later readings. With one rule
for three callers it wants to be a table: each report, and the readings that
may follow it.

**Two edges are placed against each other in four places**:
`outline_apart`'s `place` and `run`, `chart_region::proper_crossings`,
`validate.rs`'s `segments_meet` and `geom_brep::curve_pair::meet`. The fold
is where to say which of them is the home for two segments.

**The containment reading sits above the rule that uses it.**
`chart_region::point_in_polygon` is `topo`'s and the rule is `geom-brep`'s,
so the rule takes it as a closure. It moves down with the fold.

**What done is.** One rule, asked by all three, with the census's rows for a
brick in a hole green on it.

**To compare the old reader with a new one** on every pair the suites ask:
`probe/beside.py` on the branch `boxfinish/probe-outlines-beside-main`
(never merged; its commit message says how to run it).
