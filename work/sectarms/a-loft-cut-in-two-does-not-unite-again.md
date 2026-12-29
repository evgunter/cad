---
id: a-loft-cut-in-two-does-not-unite-again
kind: issue
title: A loft cut by a plane refuses the union of its two halves
status: closed
opened: 2026-12-24
closed: 2026-12-28
priority: P0
cost: M
refs: [the-carrier-ladder-cannot-read-a-spline-carrier-so-coincident-spline-faces-never-merge]
---

## What

A lofted solid is cut by a plane into A ∖ H and A ∩ H, which both build.
Their union unites again where the cut is a level or an upright plane, or a
notch out through the top, and refuses where the notch opens through one side
wall alone (*What unites now*, below). As first found every
one of them refused, `SplineCrossingUnsettled { why: Floor }` throughout:

| cut | ε | refuses |
|---|---|---|
| z > 0.6 | 1e-6 | 3 of 3 lofts |
| z > 0.6 | 1e-9 | the square barrel (others not run) |
| y > 0.13 | 1e-6 | 3 of 3 |
| notch | 1e-6 | 3 of 3 |
| notch | 1e-9 | the square barrel (others not run) |

The lofts: a square barrel (sections of half-width √2·1.0, 1.3, 1.0 at
z 0, 0.5, 1, degree 2, volume 5.792), a round barrel (circles of radius
1, 1.3, 1, volume 4.5490546790), and a twisted prism (a square and its
copy turned 0.4 rad, degree 1, volume 3.8947479920). At ε 1e-6 three
lofts of other sizes refuse alike in both operand orders.

## Why

Cutting a wall keeps the wall's whole surface on each half. The union
then stops in turn at these readings, each of which hid the next. 4 and
on were seen on a local prototype at ε 1e-6, which takes the two halves'
walls as one carrier and steps past each stop, some of them unsoundly.
With every one of them stepped past, all ten poses (three lofts cut in z,
in y and by a notch, and one order swapped) unite to the loft's volume,
area, faces, edges and vertices, so these are all the stops of those
poses at that tolerance. At 1e-9 nine unite and at 1e-12 seven: the others
meet 14. Halves that don't match were not run:

1. **An edge against the partner's untrimmed wall.** An edge of one half
   that bounds the wall, a cap rim or a corner seam, lies along the other
   half's chart and outside its trim. The boundary pass reads it clear,
   and `topo::boolean::reduce::spline_interior` walks it against the whole
   chart, where a curve lying in the surface leaves no box clear and
   proves no crossing: the walk's floor.
2. **The cut edge against its copy.** The two halves hold it on one fitted
   net, each running its own way, and `geom_brep::curve_pair::meet` read
   two copies of one net only where both run alike.
3. **The cut edge in the partner's cap.** A spline lying in a plane had no
   reading that says so: `geom_brep::curve_face::pose` sent every spline
   span to its composite, which refuses as a tangency.
4. **The cut edge against the partner's two faces at a corner**, in
   `sectors::side_read`. The edge lies on both, and each is glued to a
   face that it bounds. Against the cap, a plane, the reading descends to
   a bend that a spline has no bound for (`BooleanDecision::ConicBend`).
   Against the wall, it reads the fitted edge's end tangent, which leaves
   the wall by 2e-6 to 3e-5 over the edge's length though the edge lies
   on it: in band, or past it to a side.
5. **The same edge as a cut sector's ray**, in `sectors::cut_ray`, which
   asks that tangent again (`SectorPairRead::CutOnRay`).
6. **The two copies of the cut edge as one segment**, in
   `sectors::one_segment`, which paired lines, circles and one plane's
   sections of a cylinder or cone (`GermEdgeCarrierUnsupported`).
7. **A germ along a spline edge**, in `join::germ_locus`, which ordered
   germs along a line, a circle or an ellipse
   (`EdgeCarrierUnsupported`, site `GermFrame`).
8. **The class a glue leaves on one record**, in `one_record::worst_cell`
   (`ClassUnheld`). It bounds the moved wall's distance from the kept one
   and then reads each vertex and edge of the moved face against the kept
   record, and a spline has neither reading. The merge meets it once more at
   the cut edge, which came with the half whose wall is kept: its
   certificate names that record and not the moved face's.
9. **Which loop of a cut face is inside**, in `join::loop_roles`
   (`SectionLoopUndecided`): the barrel and the round barrel cut in z. One
   loop's region is the cut face, which lies on the other half and reads
   neither side. The other's are the walls, whose far corners are well
   outside the other half and on its walls' carriers, off their trims,
   and `point_in_solid` read each such corner in band.
10. **An edge left between two faces of one spline record**, in
    `Body::recharted_onto` (`crates/topo/src/attach.rs`,
    `OneRecordUncertified`). It is restated in the kept chart, whose image
    a certifier derives on an analytic chart alone; its derived image here
    is a fit, which no description may state. The merge is about to
    dissolve these edges.
11. **The vertex a corner seam was cut at**, in
    `boolean::edge_join::joinable` (`JoinUndecided`): the z and y cuts.
    Its regularity is read off the two walls' implicit normals, which a
    spline has none of.
12. **A cut edge that outlives the merge**, in `ops::describe_edges`
    (`EdgeUndescribed`, `SmoothAtAFit`): the notches. A wall and its
    notched piece share three edges, and once the first is dissolved
    `merge_faces::merge_group` sets a curved face aside as
    `PeriodClosure`, though a wall whose chart does not close has no
    period to close.
13. **A wall against the partner's next wall**, in the interior-loop guard
    (`ops::guard_refusal`, `CurvedPairUnsupported`): the z and y cuts.
    The two meet along the corner seam alone, which is a side of both
    charts, and the pair's boundary pass resolves no section that runs
    along a side unless that row is handed to it (`ssi_pair_boundary`).
    The guard speaks after the body is built and gated.
    PR 10458 hands it over and clears this stop, measured 2026-12-24 on
    three lofts (square, round, twisted 0.2 rad a station), each cut level,
    upright and leaning, both orders, at the least ε, 1e-9 and 1e-6, with a
    cut wall's two parts given as settled one carrier. Of the 360 pairs of
    spline walls the guard lists, main refuses 336 (every one of the 288
    that share a corner, and 48 of the 72 that share nothing) and 10458
    none. That is the guard's own listing: the 162 operations on the same
    halves all stop at 1, with 10458 in.
14. **At tighter tolerances, a face about a shared line**, in
    `recl::resolve_edge_edge` (`LineMaterialUnread`,
    `LineUnread::Contradicted`): the twist cut by the notch at 1e-9 and
    1e-12, and the round barrel cut in y and by the notch at 1e-12. An edge
    reads on one side of the partner's face along its extent and on the
    other at its point. Traced on the twist at 1e-9, with every other stop
    answered: the glue's record puts a cut edge on the partner's wall
    (`sectors::Departed::Recorded`), and the line cone measures the same edge
    again (`link::Cone::reads_given_departed`). The edge is a fit whose end
    tangent leaves the wall's tangent plane by 2.9e-8 over the edge's
    length, so the cone decides it off and the two are read as a
    contradiction. The round barrel's at 1.37e-12 is the same, 1.4e-11 off.
    Each such edge is certified within ε of the wall. Answered: the site
    takes what the tangent of an edge that the record puts on the partner's
    wall stands off that wall as the tangent's error, and reads the edge in
    its own face's plane (`recl::laid_in_faces`).
15. **A loft cut twice**, in the interior-loop guard again
    (`CurvedPairUnsupported`, two splines), with PR 10458 in: the barrel and
    the twist, cut at two heights into three pieces
    (`work/sectarms/a-loft-cut-twice-does-not-unite-again.md`). Answered for
    unions in steps: the guard is handed a side that two walls share whole
    (`spline_known::whole_side`), and for one n-ary union in every
    order.
16. **Two lofts built apart that share a wall**, in the join
    (`EulerOpError::DescriptionUncertified` on a minted edge,
    `CertifyError::Row` with `RowRefusal::Image`): the row that states the
    edge on its two walls is not the edge on them. The two lofts of
    `sweep`'s `lofts_sharing_a_wall_unite_subtract_and_do_not_overlap` met
    it, without 1. No cut loft has met it. The join copies each side edge of
    the wall, the second copy run back, and kept the row on the parameter
    the edge had.
17. **A divider inside a glued wall, read against the partner's half of the
    wall** (`CurvedSectorSideUnsupported`, from `sectors::charge_clears` in
    `recl::resolve_edge_edge`): the twist cut by the notch at 1.37e-12, both
    orders, past 14. The divider halves a wide sector and takes its
    direction from the sector's fitted edges, so it measured 5.4e-11 off the
    partner's face, where the record was not asked, since it is no edge.
    Main at 0a429e6f53 reads the same corner within the band, and unites
    both. What changed it is not traced.

    **An answer that nothing needs yet** is at commit `a1727fd80dc`, on the
    branch `sectarms/germs-order-along-a-spline-edge`: a divider is drawn in
    its own face, so where that face is glued one carrier with the
    partner's, the glue's record puts the divider on the partner too
    (`BoundCarriers::start_on` and `end_on`, for edges and dividers alike,
    with rows and mutants). On 0a429e6f53 no body changes with it: 54 cut
    lofts, 38 unions of notched lofts and 70 operations on a ball and a rod.
    Main's measurements put each divider that it answers for within 2e-3 of
    the band's zero. The row is
    `work/sectarms/a-corners-divider-is-measured-against-a-face-its-own-face-is-glued-to.md`.

2 and 3 are answered, and 6, 7 and 9: `sectors::one_run`,
`join::ends_facing`, and `spline_region::none_within`, by which a spline
face with no point near a point says nothing about it. 11 is answered by
`edge_join::class_beside_a_spline`. 4 and 5 are answered from the glue's
record where a vertex of each half meets and where a vertex pierces a
face. 1 and 8 rest on one reading of two spline faces as one surface, by the
distance between their nets (`crates/topo/README.md`;
`work/sectarms/two-faces-on-one-spline-surface-are-not-read-as-one.md`). The
crossing stage's use of it, 1, reads the glue's record
(`crates/sweep/tests/a_cut_loft_unites_again.rs`). It answers 8 at the
glue too; at the merge the
cut edge is read by the certificate that names the kept record
(`one_record::spline_cells_hold`). 10 is answered by taking such an
edge's curve off the body until the merge's surgery is over, then asking
whether the edge is gone (`crates/topo/README.md`,
`[topo.one-record.withheld]`). It is shown on a notch in a domed cube, on a
record of its own (`crates/topo/src/merge_faces_spline_rows.rs`), and on
the cut lofts below. 12 is
answered by reading the wall's period off its
net's two sides (`topo::merge_faces`, `simply_connected`), and had not been
met on a cut loft outside the prototype before the measurement below, which
has it in. 13 is answered by PR 10458. 14 is answered by
`recl::laid_in_faces`. 16 is answered by `geom_brep::Pcurve::run_back`,
which restates the row with the edge (`chord_join::run_back`). 17
is no longer met. 15's n-ary union has no answer yet, and is
`work/sectarms/a-loft-cut-twice-does-not-unite-again.md`.

**What unites now**, measured 2026-12-28 on main at 0a429e6f53: the three
lofts below, at 1e-6, 1e-9 and 1.37e-12, each cut in z, in y and by the notch
x > 0.5, −0.2 < y < 0.3, z > 0.6, which runs out through the top. All 54
unite, each to the loft's volume and area, 6 faces, 12 edges and 8 vertices,
with a closed mesh. Each of the
nine poses has a row, both orders, in
`crates/sweep/tests/a_cut_loft_unites_again.rs`, and two more hold that a
reunited loft, cut at another height or united with a block, answers as the
uncut one does.

The other notch, which opens through one side wall alone, was measured
2026-12-26 with PR 10732 on main at 24ad2408ab: three lofts of three stations (half widths 1, 1.2, 1, square and
with sides bulged by 0.2, and a square turned 0.2 rad a station), each union
in both orders at 1e-6, 1e-9 and 1.37e-12.

| cut | unites |
|---|---|
| level, z > 0.6 | 18 of 18 |
| upright, y > 0.13 | 18 of 18 |
| notch, x > 0.3, −0.4 < y < 0.35, 0.5 < z < 1.1 | 0 of 18 |

Each that unites has the loft's volume and area, 6 faces, 12 edges and 8
vertices; its mesh was not asked. The square barrel's level cut is a row
(`crates/sweep/tests/a_cut_loft_unites_again.rs`), and the others have none.
The notches refuse `CurvedBooleanUnsupported` on a spline face, not yet
traced to its door, but for the turned loft's two at 1.37e-12: one refuses
`Escalated` (`PierceCurvature`) and one as 14 does.
They are `work/sectarms/a-loft-notched-does-not-unite-with-its-notch.md`.

Measured 2026-12-24 on PRs 10392, 10706, 10489, 10732, 10458 and 10531
together with the readings of 8 at the merge and of 14, no stop stepped past: three
lofts of three stations (half widths 1, 1.2, 1, square and with bulged
sides, and a square turned 0.2 rad a station), each cut in z, in y and by a
notch, both operand orders. The notch is the brick x > 0.5, −0.2 < y < 0.3,
z > 0.6 of a loft from z = 0 to 2, which runs out through the top: a notch
that opens through one side wall alone is another cut, and not measured here. At 1e-6 and 1e-9 all 18 unite and at 1.37e-12
16, each to the loft's volume, 6 faces, 12 edges and 8 vertices, with a
closed mesh. The other two are the twist's notch, at 17. Without 14's
answer the twist's notch at 1e-9 and the round barrel's at 1.37e-12 refuse
too.

## Done when

The three lofts, cut by each of these at ε 1e-6, 1e-9 and 1e-12, unite to
the loft's volume and area, with a closed mesh.

- 2026-12-24 — dispatched: SECTARMS builds it, across PRs 10706, 10489, 10732, 10458 and 10531 and the rows its log names. (SPLICE orchestrator)
- 2026-12-28 — closed: every cut above unites, on rows. Left on rows of their
  own: the notch through one side wall alone
  (`a-loft-notched-does-not-unite-with-its-notch`) and 15's n-ary union
  (`a-loft-cut-twice-does-not-unite-again`).
