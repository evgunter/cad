---
id: the-slotted-pyramid-floors-at-eps-1e-12
kind: issue
title: Main's slotted pyramid is refused at ε = 1e-12: the walk reaches the depth floor on the base plane and the needle, the needle's frame read wide
status: review
opened: 2026-12-22
priority: P2
cost: E
branch: embedgate/pyramid-1e-12
pr: 9759
---

## Finding

Main's slotted pyramid
(`topo clearance::vertex_alone_rows::a_pair_beside_a_vertex_two_faces_share_alone_is_never_offered_to_the_verifier`)
is certified by the at-rest gate's whole-body ask at the default ε, 1e-9
and 1e-6, but refused at 1e-12: the walk reaches the depth floor, and the
floor reads as `EmbeddingUncertified` (about 50 s, local, CI's build
settings). The row allows the refusal at that leg and holds it to the
uncertified finding, never told it crosses.

The needle's corner, the default ε's cause
(`work/embedgate/the-gates-whole-body-ask-cannot-certify-the-slotted-pyramid-at-the-default-eps.md`),
is not where this leg ends; no piece of the pair below is ever presented,
so `sign_on` is never asked.

## Diagnosis

A probe on `first_order` and `clearance`'s depth floor (2026-12-22,
`CAD_TOLERANCE_EPS=1e-12`, CI's build settings; the row runs in 37 s)
reads one floor refusal: `Uncertified { 2v1, 6v1, Edge(4v1), Departure }`
at pair depth 61.

- `2v1` is the base plane `z = 0`, its frame exact. `6v1` is the needle,
  the slot's end face, normal `(0.894, 0, 0.447)`. They share the needle's
  base edge `4v1`, `(0.5, −s, 0)` to `(0.5, s, 0)`, `s = 10` bands
  `= 1e-10`: `2e-10` long, twenty bands.
- In all 258 `first_order` calls on the pair both sides answer
  `Unpresented::Local(None)`, at every depth to the floor. The needle's
  local boundary is all three of its edges with both base vertices `4v1`
  and `5v1`, in every cell; the plane's is the slot's end and sides
  (edges 2–4) at `4v1` or `5v1`.

Two causes, compounded.

1. **Conditioning, on the needle.** The needle's frame encloses its
   normal's `y` as `[−1.3e-6, 1.3e-6]`, and its `u_ref` as widely.
   `geom_brep::newell_plane` (test-support; the fixture's
   `test_support_fixtures::plane` calls it, here at `T = Interval`) sums
   `(p − centroid) × (next − centroid)` about an inexact centroid: terms of
   size one cancel to a `y` that is exactly zero, carrying about `1e-16`,
   normalized by the normal's magnitude, about `2s = 2e-10`. So the
   needle's vertices' chart places are smeared about `±1e-6`, its window
   with them, and no cell of it isolates a vertex at any depth (the floor
   cell at `u ≈ −2e-6` holds both base vertices, at `u ≈ ±1e-10`). A
   tighter evaluation of the same normal reads its `y` as zero.
2. **The depth floor against a twenty-band feature, on the plane.** The
   base plane's floor cell is at `2^-40` of its window's area
   (`DEFAULT_MAX_CELL_DEPTH`), halved evenly (`Axes::Metric`, the wider
   side), about `1.9e-6 × 3.8e-6`; the slot end's corners `4v1` and `5v1`
   are `2e-10` apart in `y`, so every cell near them holds the whole end
   edge with both its corners. The floor allows a `y` width of about
   `2e-12` halved on `y` alone, but the presentation names no axis
   (`Local(None)`).

## Fix

Ruled local by the orchestrator (2026-12-22):

1. `newell_plane`'s normal by the tightest evaluation over the polygon
   (the vertex cross product, or the like), keeping its `onehome` expect.
2. The plane presentation names the axis across a short edge it holds with
   both its ends (`Local(Some(axis))`), so the walk halves across it: a hint
   only, which a wrong choice spends depth on and never soundness.

A reading of a cell holding a whole short edge with both its corners, or a
different depth floor, stays closed unless these two do not certify the
pyramid at `1e-12`.

Fix 1 alone certifies the pyramid at `1e-12`, so the hint (2) is not
built: the ruling held it open only for the case where 1 did not certify.
`geom_brep::newell_plane` (test-support) now reads its normal sum two
ways and keeps the better:

- the fan about the polygon's first vertex, each fan triangle crossed at
  its vertex opposite its longest edge (Kahan's choice, picked by
  `Real::select_le_zero`, so an undecided pick is the hull of both
  crosses);
- the cyclic sum about the centroid, as before.

At an enclosure the two are met, component by component
(`Real::meet_readings`), the centroid form first: a symbolic meet keeps the
first reading's expression, and no zero is proved off the fan's selects.
(The fan was first until 2026-12-24, which left
`chart_region::lane_rows::a_shallow_touch_reads_alike_over_a_box_and_at_its_members`
red.) At `f64` the meet is the centroid form alone, so where its plane is
refused the fan's is certified instead.
A difference `p − p0` is exact only where the points are Sterbenz-close
or dyadic. On the needle, both orders read the normal's `y` tight (about
`1e-15` wide, not `1.3e-6`), as does its `u_ref`. Its base vertices sit
apart in its chart, and the walk certifies the pyramid without reaching
the floor. The centroid is still the frame's origin.

Neither form bounds the other. The fan is tighter on needles and thin
quads; the centroid form passes some thin strips with vertices along
their long sides that the fan refuses. A random search over planar strips
`10.5ε` to `100ε` across, turned, at `f64` from every start (18,172
loops), found the fan alone refusing 226 at ε = `1e-9` and the met plane
with its fallback refusing 108. Nothing is refused at `1e-6`, and at
`1e-12` nearly every such strip is past `f64` by either form. What
certifies there still depends on the start vertex. At `Interval`, over
6,756 such loops, the centroid form never certified a loop the fan
refused, so the meet is a safety net with no measured witness.

The fan crossed at `p0` alone moved two rows in the full set (PR 9759's
first CI, head `08ac6a9c06`):

- `topo props::exact_enclosure_rows::the_enclosure_holds_the_exact_volume_read_through_the_records`.
  Two of its 24 needles, `10.5ε` across, escalated at
  `newell_plane_residual` (`1.04e-9` and `1.18e-9` against a zero band of
  `1e-9`). A fan from any corner of a thin quad holds a triangle whose two
  long sides cross nearly parallel, rounding about `1e-16·L²/w`. The
  centroid form has the same flaw and passed these by luck. With the
  corner choice all 24 build at every ε, `1e-12` included, where 6 of 24
  built before. So the row now owes all 48 readings at every ε.
- `topo held::tests::a_far_station_whose_enclosure_straddles_the_zero_band_holds`.
  Its wall, built `(100, 100, 100)` off the origin, now has a frame tight
  enough that every station reads `Zero`, so the row's premise (some
  station undecided) failed. The wall is now built `(1000, 1000, 1000)`
  off, where four of the five stations read undecided and none definite.

- `topo tongue_rows::at_interval::rows::a_thin_wedge_whose_hinge_ends_at_an_obtuse_corner_is_embedded`
  and `…_acute_corner_is_embedded`, at 1e-12. Their poses were pinned
  unbuilt there (`newell_plane_residual`, `carrier_on_surface`) and now
  build, so the pins are gone and every leg reads both poses.

With the corner choice, the slow set's `tongue_rows` (local, CI's build
settings) moved only toward building. At `Interval` at 1e-12 the face-through,
far-corner and dip censuses now read every setting, as `f64` does:
27, 72 and 24 read, where 21, 56 and 18 were read with 6, 16 and 6
unbuilt. The control tongue's posed bodies build 5 of 5 at the default ε
at both scalars, and 3 of 5 at 1e-12 (noted on
`work/embedcorner/the-control-tongue-posed-off-its-axes-does-not-build-at-some-eps-its-newell-planes-undecided.md`).
`the_control_tongue_is_never_told_it_crosses` at `Interval` at 1e-12 is
red here and on the gate tip `2f3cc3c2a1` alike (its pair `A`, `G`
`Uncertified { Departure }`). That predates this change.

Rows (`geom-brep newell::tests`):
- `a_needles_normal_is_read_tight_at_the_interval_lane`, in both vertex
  orders, unturned and turned. Red on the centroid form alone, and on the
  fan crossed at `p0` (turned, apex first: about `1.4e-6` wide).
- `a_thin_quads_plane_is_certified_from_every_corner`, its fan's own
  plane at ε `1e-9` from every start. Red on the fan crossed at `p0`.
- `a_strip_the_kahan_fan_refuses_is_certified_on_the_centroid_form`,
  a hexagon and a heptagon whose fan alone is refused at ε `1e-9`. Red
  where the centroid form is not asked. The pyramid row now asserts that the
finish certifies at every ε, 1e-12 included.
