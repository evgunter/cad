---
id: the-second-order-arm-certifies-a-declared-wedge-0-edge
kind: issue
title: The engine's own cusp test still stands beside the second-order arm that reads what it refused
status: open
opened: 2026-10-28
priority: P2
cost: H
refs: [9191, 8634, 8533, 8624, tier-3-reads-a-spline-faces-wedge-from-its-jet]
---


## Finding

The *Self-intersection scope* clause (`docs/ERROR-DESIGN.md`, E7)
lists three local certificates for a touching pair. SELFX built two:
departure and monotone (`crates/topo/src/injective.rs`). The third,
**second order at a declared wedge-0/2π edge**, is not built.
`docs/SELFX-SPEC.md` item 2 allows that order: land the first two,
have the cusp seam refuse typed, and file the arm as its own row. This
is that row.

## Where it stands

- `cusp` (`crates/topo/src/injective.rs:1863`) reads a wedge-0/2π
  shared edge: the two faces' outward normals are opposed at the
  middle of the side each presents on it, decided `Zero` at
  `self_intersection_cusp`. `departure` then returns `Outcome::Cusp`
  (`:1688`).
- The sweep (`crates/topo/src/clearance.rs:1092`) splits such a pair
  like any uncertified one until `CUSP_DEPTH` (`:151`, 10). Past that
  depth it refuses `EngineRefusal::Uncertified { arm: SecondOrder }`,
  naming the faces and the shared edge. The split depth keeps the
  cells away from the edge decided, and a violation there reported
  first.
- Pinned by
  `crates/sweep/tests/self_intersection_proves_injectivity.rs:363`
  (`a_declared_wedge_0_kiss_refuses_naming_the_second_order_arm`): the
  kiss refuses with `SecondOrder` on the kiss edge. It costs about 340
  cell pairs, and about 38 s unoptimized.

## What the arm owes

At a wedge-0 edge the two faces leave the edge on the same side, so no
first-order separator exists. The arm decides the sign of the faces'
separation at second order: the difference of their normal curvatures
across the edge, along the edge, under one presentation of both. When
the arm lands, the kiss row flips from a refusal to `Holds`.

- 2026-11-02 — moved from CLEARTAIL to CLEAR when CLEARTAIL merged back into CLEAR (the budget rule now counts P0/P1 only); id and body unchanged.

## Census: 35 cylinder/cylinder tests at the at-rest gate, and 4 at a vertex (EMBED, lane embed/trace-cylinder, 2026-11-21)

Traced from the per-solid census (`measure/gate/census-c2a0c41f40.json`
on `embed/gate-measure`, bucket "second order, edge, cylinder/cylinder"),
on `embed/trace-cylinder-measure` with `CV_TRACE=1`. All 35 refuse at
the sweep's `Outcome::Cusp` past `CUSP_DEPTH` (`CVR cusp depth=10`),
both faces presented `Of(Side)` on the shared edge: this row's ground
exactly, on valid bodies built legal at rest on purpose
(`a_knife_edge_fillet_builds_where_its_ball_is_defined` 9,
`m10_2_measure` 4, `a_swept_cusp_is_legal_at_rest` 4,
`wedge_end_doors` 3, `topo r2_probes` 2, `blend_recourse_followability`
2, `two_wedge_ends_on_one_line` 2, 9 singletons). Cheapest:
`editor-core::all m10_2_measure::a_split_half_of_a_cusp_extrude_gathers`
(0.10 s). With the at-rest gate these are 35 finished bodies refused at
their door, which is P0's description; the priority above predates the
gate.

Four tests of the cylinder/cylinder vertex bucket look like the same
ground at a vertex the pair shares alone, read by departure, not by the
cusp test: `review_4831_probes` p1 (a bore inside a tall disc touching
its wall), p8, p10, and `a_closed_conic_in_the_partners_face::a_kept_rim_leaving_along_the_dropped_faces_boundary_c…`.
Both faces are presented `Of(Point)`; the one plane `planes_through`
builds at the vertex signs one face and gives `None` on the other at
depth 40. The fixtures are tangent poses, so the two walls share a
tangent plane at the vertex; that they do is read off the fixtures,
unchecked, and so is whether `the-vertex-alone-plane-leans-along-a-cells-long-metric-side-so-an-anisotropic-pair-splits`
is the nearer cause for any of them.

## Instances in the per-solid census (EMBED trace lane, 2026-11-21)

**19 tests refuse `Uncertified { SecondOrder }` at an edge** in the
census's small buckets (main `c2a0c41f40`, the at-rest gate): cusp
bodies the suite holds legal at rest (`a_swept_cusp_is_legal_at_rest`,
`a_knife_edge_fillet_builds_where_its_ball_is_defined`,
`a_minted_vertex_on_a_curved_face`, `an_arc_tangent_at_a_boolean_vertex`,
`a_box_along_a_fillets_line_arc_junction`, `pi_seam_and_kiss_through_the_boolean`,
`m10_2_measure`'s cusp documents), over plane/cylinder, cylinder/plane,
sphere/cone, cone/sphere and NURBS pairs. One traced:
`a_knife_edge_fillet_builds_where_its_ball_is_defined::a_crescent_whose_arc_is_shorter_than_its_foot_refuses`
refuses `SecondOrder` on its cusp edge `6v1` in 0.03 s, the fixture's
extrude finished body refused at the gate. The rest are assigned by the
refusal's arm, unchecked. Two more of that arm are not cusps and are
not counted here: `review_r1_tier_gate_probes::r1_a_wedge_in_band_only_at_its_apex_edges_length_ships_as_a_corner`
(in band by its own construction) and
`spheres_crossing_off_every_edge::a_ball_on_the_centre_line_builds_at_every_radius_and_depth`
(untraced).

## Tangent ruling contacts between two cylinders in the census (EMBED lane `embed/iso-end`, 2026-11-22)

In these 4 the partner cylinder is presented and the carrier arm is tried. The partner's rate across its side straddles zero (`departs=None`) because the two cylinders are tangent along the shared ruling, a second-order contact no first-order arm reads.

Measured on `embed/iso-end-measure2` (`origin/embed/gate-measure` @ `ebb2e6f8e` plus `embed/iso-end`'s diff), where each refusal is the same pair, test by test, as on the trace run that named the exits (`embed/iso-end-measure` @ `030c75763`, `CV_TRACE`).

- `editor-core::all emit_curved_rim_chord::a_post_across_the_piece_of_a_notched_circle_through_0_unites`
- `sweep::all parallel_cylinder_join::rods_across_the_wall_join_along_their_rulings`
- `sweep::all parallel_cylinder_join::the_walls_join_along_their_carried_rulings`
- `sweep::all a_ruling_through_a_box_corner_edge::a_wall_through_a_box_edge_builds_every_op_but_the_ring`

## Built for analytic carriers (EMBEDCORNER lane `embedcorner/second-order-arm`, 2026-12-03)

The edge half is built, with EMBEDCORNER's vertex half as one arm
(`injective.rs`: `second_order_edge`, `curving`, `curves_off`). At an edge
tier 3 classed `End`, one face's carrier is the separator `ψ` and every
piece of the other, presented with its zero on the edge, curves off it:
`(ψ∘Φ)_ww / (|∇ψ|·|Φ_w|²)` over the rectangle (`Psi::second`), decided one
strict sign, its sagitta at tier 3's run from the edge past the band. An
undecided enclosure splits, naming `SecondOrder` at the edge. The kiss
row is now `a_declared_wedge_0_kiss_holds_by_the_second_order_arm`, and
holds at both scalars. Through the census door every cusp body of the
spike's list holds but one.

**What remains, and why this row stays open:** a pair neither of whose
faces is a plane, cylinder, sphere or cone (`implicit_of`) has no `ψ` and
refuses at once, as before. Witness:
`a_cusp_loft_passes_with_its_nurbs_seam_unjudged` (NURBS loft,
`Uncertified { Edge(9v1), SecondOrder }`, unchanged). The spike measured
its enclosure decided at depth 23 with the surfaces' own normal
curvatures, so the reading exists; what is missing is a separator.

## Re-measured on main `f24eb92313`: two NURBS lofts are left, and the fix is a fork (EMBEDSMOOTH lane `embedsmooth/wedge-zero`, 2026-12-13)

**The torus is built.** `implicit_of` has had a `Torus` arm since
`3f01d14746` (`Implicit::Torus`, with its `Psi::second` closed form). So
the old title's "or torus" no longer held, and the title now says spline.
`implicit_of` still returns `None` for `Spindle`, `Nurbs` and `Approx`.

**The census door** was ported from `embedcorner/second-order-arm-measure`
(`TMP_GATE`, `clearance::tmp_gate`), run at f64 and never committed.
Results:

- The modules this row names, in `sweep`: 4132 solid reads. Their
  verdicts: 4042 `Embedded`, 26 `Crosses`, 59 `Departure` refusals,
  2 `Budget` refusals and **3 `SecondOrder` refusals, all at an edge,
  all on NURBS lofts**. One test of the 155 was stopped after 49 min
  (`spheres_crossing_off_every_edge::a_ball_near_tangency_builds_at_the_default_band`).
- A partial pass over the rest of `sweep` and `editor-core` (about 90k
  reads) found the same loft and no other `SecondOrder` refusal. That
  pass was stopped at its time limit, so it is not a full census.

**The refusals are:**

- `a_swept_cusp_is_legal_at_rest::a_cusp_loft_passes_with_its_nurbs_seam_unjudged`:
  `Edge(9v1)`, faces `5v1`/`6v1`. The lune is lofted between two equal
  sections, so the seam is the vertical line through the cusp point.
  `injective` from the suite's own helper refuses the same way in
  0.28 s (78 splits, 33 certified). The `Interval` loft of the lune
  panicked in the probe, and that was not traced. The editor twin
  `m10_2_measure::a_cusp_loft_document_gathers_with_its_nurbs_seam_unjudged`
  refuses the same way.
- `a_swept_cusp_is_legal_at_rest::a_loft_whose_sections_disagree_passes_with_the_seam_unjudged`:
  `Edge(6v1)`, faces `4v1`/`5v1`, in both orders. The seam is a cusp at
  one section and a corner at the other.

**The census's other cases, read again:** they no longer refuse
`SecondOrder`.

- The 35 cylinder/cylinder cases and the knife-edge crescent are all
  `Embedded`. That includes `m10_2_measure::a_split_half_of_a_cusp_extrude_gathers`
  and `a_crescent_whose_arc_is_shorter_than_its_foot_refuses`.
- So are the four ruling contacts (`parallel_cylinder_join` ×2,
  `a_ruling_through_a_box_corner_edge`, `emit_curved_rim_chord`), and
  `spheres_crossing_off_every_edge::a_ball_on_the_centre_line…` (850
  reads).
- The vertex bucket `review_4831_probes` p1, p8 and p10 now reads one
  solid each `Crosses` at 8.9e-16. That is TANG's
  `a-nested-internal-kiss-subtracts-as-two-pi-seams-and-a-record-where-its-crescents-are-material`,
  not this row.
- **Not run:** `topo`'s `r2_probes` (its lib-test build ran out of
  memory on this box) and `step-import`'s
  `review_r1_tier_gate_probes::r1_a_wedge_in_band_only_at_its_apex_edges_length_ships_as_a_corner`.

**Why no fix was built.** Each witness is a wedge-0 at a straight
seam, and both walls are NURBS. No first-order separator parts a
wedge-0. For the arm to read it, a design choice is needed between
these options:

1. **A fitted separator.** Build a cylinder whose axis is parallel to
   the straight seam, tangent to one face along it, at that face's
   normal curvature across the seam. Its residual is conceded within
   the band, as the lens's pencil concedes its own. This covers straight
   (and circular) seams only.
2. **A NURBS face read as the analytic surface it is.** A wall lofted
   between equal arcs is exactly a cylinder, so `implicit_of` would
   return that carrier and the arm would run unchanged. This covers
   both witnesses, but no general spline wall.
3. **A separator-free second-order reading.** Present both faces across
   the seam in one parametrisation and bound the remainder. This is the
   reading the spike decided at depth 23 on this loft, using the
   surfaces' own normal curvatures. It covers any G1 seam, but its
   soundness argument has not been written.
4. **A spline implicit** (implicitization or a local algebraic fit).
   This is the heaviest option.

Coupled with any of the four: `end_parted` reads a piece's zero only
along edges that tier 3 classes `End` or `Seam` (`tangent_along`). Tier 3
classes no spline-beside edge its stations agree on (PR 9264: no bound
carries the stations' reading across the spans,
`a-spline-faces-smooth-edge-walk-carries-no-drift-bound`), so it would
have to class these edges, or the arm would have to take the cusp test's reading in its
place. The sibling row
`two-spline-walls-tangent-along-a-non-planar-edge-have-no-separator`
holds the same fork for a G1 seam. The witnesses here rule out that
row's options 1 (the graph's value) and 3 (one net across a knot) for a
wedge-0.

## Weighed by two designers; put to Ev in `[ev]` PR 9191 (2026-12-13)

Agreed, decided by existing rulings: the arm is built on PR 8634. Its
separator for a pair with no implicit carrier is `Psi::Quadric`, the
mean of the two faces' osculating paraboloids at the shared edge, with
a carrier tried first. It is entered where the order-one enclosure
holds zero. Witness 2 is read by the depth. `cusp`, `Outcome::Cusp`
and `CUSP_DEPTH` retire after a census.

Ev's call, open on PR 9191: tier 3 reads every face's wedge and κ_rel
from its parametric jet, so the by-kind exemption of spline-beside
edges retires (check 4, `rim_wedge`), with a census. Also the order:
that change first, or the arm first under an interim band guard on an
unclassed edge. And a minor confirmation on a crease closing to wedge
0 at a tied vertex.

## Decided (Ev, PR 9191, 2026-12-14)

Ev approved: tier 3 reads a spline face's wedge from its jet
(`tier-3-reads-a-spline-faces-wedge-from-its-jet`, P1), and the tied
vertex is legal where jet-determinate. No preference on order; the
orchestrator orders that row first, so this arm needs no interim guard.
This row then builds the arm as agreed: on PR 8634's sign-and-depth
readings, `Psi::Quadric` (the mean of the two faces' osculating
paraboloids) where no carrier reads, entered where the order-one
enclosure holds zero, witness 2 read by the depth, and `cusp` /
`CUSP_DEPTH` retired after a census. It waits on that row and on 8634.

## The end between two spline faces is built (EMBEDGATE lane `embedgate/spline-quadric`, 2026-12-23)

`crates/topo/src/injective/quadric.rs`: the mean of the two faces'
osculating paraboloids at a point of the shared edge, asked where tier 3
classed the edge an end and neither face has a carrier. Each face is held
to its own side by its bend over the whole cell. The pair is conceded one
ε for the two faces' depths together, and one for the edge's two heights
off the quadric. The lune
loft (`a_cusp_loft_passes_with_its_nurbs_seam_unjudged`'s body and its
editor twin) reads `Embedded`.

It waits on neither row named above: the depth is read by main's
`order_two::depth`, and the bend keeps the sagitta at tier 3's run
(`curves_off`), which PR 8634 would replace by its sign alone.

**Left of this row:**

- **`cusp`, `Outcome::Cusp` and `CUSP_DEPTH`** retire after a census.
- **An end met along a chart curve or at a corner on its vertex** has its
  own row, `the-quadric-between-two-splines-reads-an-end-only-along-a-side`.

## The crease that closes to a cusp is built (EMBEDGATE lane `embedgate/closing-crease`, 2026-12-24)

Witness 2, `a_loft_whose_sections_disagree_passes_with_the_seam_unjudged`,
spent 65,536 pairs beside the vertex its crease closes at. `closing_crease`
(`injective.rs`) reads the same quadric there, chosen at the vertex:

- **It asks tier 3's tie** between a rim of each face at the vertex. With
  none it reads nothing. Tier 3 keeps no closing end beside a spline face,
  which would be the crease's own fact
  (`tier-3-keeps-no-closing-end-of-a-crease-beside-a-spline-face`).
- **It asks nothing of the crease's turn**, as PR 9191 has it. The rate's
  own sign says whether the faces open or cross: a rate toward the bend
  costs no depth, and one against it is conceded only within the pair's ε.
