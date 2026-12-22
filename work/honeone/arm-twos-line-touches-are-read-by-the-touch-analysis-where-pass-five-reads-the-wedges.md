---
id: arm-twos-line-touches-are-read-by-the-touch-analysis-where-pass-five-reads-the-wedges
kind: issue
title: Two solids' coincident line edges, and an edge in another solid's face, are read by rest::meet where unrecorded and by the wedge reading where recorded
status: closed
opened: 2026-12-19
closed: 2026-12-22
priority: P1
cost: M
branch: honeone/arm-two-reads-the-wedges
pr: 9748
refs: [an-edge-on-face-overlap-is-certified-from-its-bounds-without-its-record, touch-sites-read-no-side-for-an-edge-on-a-ruled-face]
---


Found by `coincident-edge-and-edge-in-face-wedges-are-read-by-two-readers`'s
lane (branch `honeone/one-wedge-reader-on-a-line`), in its re-census of
the readers of "do two materials meeting along one line overlap there".

## What

That lane put tier 3′'s own-solid questions on one reading: pass 5's
two coincident edges (`census.rs` `ee_overlap_sides` → `line_wedges`)
and pass 4's edge lying in a face of its own solid, planar or curved
(`census.rs` `edge_in_own_face`), both read through `census::wedge`
and `census::strictly_inside` (names `LINE_WEDGE`); the Boolean's result
gate (`boolean/ops.rs` `coincident_wedges_disjoint`) reads `line_wedges`
too. Between two solids the same question is still read a second way:

- Pass 5 runs over every edge pair, whatever its solids
  (`census.rs` `sweep_edge_edge` → `pair_edge_edge`), and reads a
  certified collinear overlap's sides by `line_wedges`.
- Arm 2 reads an UNRECORDED overlap between two solids as a touch site
  (`census.rs` `TouchSite::of`: `EdgeEdgeOverlap` → `TouchSite::EdgeEdge`,
  `EdgeFaceOverlap` → `TouchSite::EdgeInFace`), by `rest::meet` over two
  `Link::touch_on_edge` links at the overlap's midpoint, or the edge's
  link and the face's at each cell's middle (`TouchSite::links`), under
  the touch analysis's names (`LINK_PLANE`, `LINK_WEDGE`, …).

So whether two solids' coincident line edges overlap is read by the
wedge reading where the pair is recorded and by the touch analysis where
it is not, and the two can disagree in band. Pass 4's
`edge_in_own_face` answers `None` for an edge of another solid, "whose
touch arm 2 reads"; arm 2's records (`sweep_cross_solid_backstop`'s
`recorded`) are vertex–face and vertex–vertex rows only, so whether a
RECORDED edge–face overlap between two solids is read for sides anywhere
is unverified.

## Owed

One reading for the line touch sites, own solid or two: arm 2's
`TouchSite::EdgeEdge` and `TouchSite::EdgeInFace` verdicts through the
wedge reading (`edge_in_own_face`'s reading without its same-solid
gate, and `line_wedges`' per pair), the touch analysis keeping the
points (vertex links, `EdgeCross`), with an agreement test on the
existing arm 2 witnesses; and the recorded edge–face case above checked
and, if unread, read.

## Closed

Branch `honeone/arm-two-reads-the-wedges` (cross-program sitting while
HONEONE is `ready`).

Arm 2's two line sites between two solids now read by the wedge
reading (`census.rs` `TouchSite::along_a_line`, called first by
`TouchSite::verdict_at`): `TouchSite::EdgeEdge` by `line_wedges` at the
middle of the shared span, as pass 5's `ee_overlap_sides` reads a pair
it certified; `TouchSite::EdgeInFace` by `edge_in_face_sides` (pass 4's
reading, split out of `edge_in_own_face`, whose same-solid gate stays in
the pass-4 wrapper) at the middle of every cell, a crossing at any cell
over a refusal at another (`TouchSides::of_points`). A wall on the face's
plane still descends to the touch analysis (`touch_reading`). A line
touch with a face that is not planar, a ruled wall included, stays on
the touch analysis (`TouchSite::touch_verdict_at`), which refuses it as
the exclusion step's clause says (`crates/topo/README.md`, "any other
touch a curved face takes part in refuses"): the edge's length is the
wrong lever for a ruled wall's tangent, and between two edges there is
no chord reading. The reading's result is `census::TouchSides`, since
`TouchVerdict::Rest` is a certificate only `rest::judge` mints.

What moved: the lever. The touch analysis claimed a crossing only
inside its ball; the wedge reading levers a sheet at the edge's length.
`crossing_cuts::the_touch_analysis_reads_every_cell_of_an_edge_in_a_face`
(an L-plate's 1 m edge on a slotted floor, its bottom tilted so the
upright's far end dips 12ε into the floor) read `InBand`, and now reads
`Crossing` at both cells, which the geometry bears out.

Pinned by `census::edge_in_face_agreement::arm_twos_line_sites_read_as_the_touch_analysis_did`
(eleven two-solid bodies, seven edge-in-face and four coincident-edge,
rests and crossings: the wedge reading and the touch analysis it
replaced answer alike), with `the_wedge_reading_and_the_touch_analysis_agree`,
`crates/topo/tests/a_doubled_line_does_not_revert.rs` and
`crates/topo/tests/a_face_inside_an_edges_wedge_refuses_at_tier_3_prime.rs`
unmoved.

The recorded edge–face case: checked, and read only in part. A backed
cross-solid edge-in-face cell leaves no finding (`ef_overlap_lane` goes to
`edge_in_own_face`, `None` for two solids), and arm 2's records are its
`vf` and `vv` rows and shared keys. So its run is read through its bounds
where they are a vertex-on-face or vertex–vertex record or a shared key
(the whole link there holds the edge's faces), and not at all where they
are vertex-on-edge records or boundary crossings, which arm 2 does not
read as sites. How to read it is the open choice of
`work/censusread/an-edge-on-face-overlap-is-certified-from-its-bounds-without-its-record.md`
(whether the lane demands the edge–face record, which arm 2 would then
read as a site), so the evidence and the options went there. The ruled
residue is `work/censusread/touch-sites-read-no-side-for-an-edge-on-a-ruled-face.md`,
with this change's seam noted on it.

Sweep (readers of "do two materials meeting along one line overlap
there", by `rest::meet` / `rest::judge` / `line_wedges` /
`edge_in_face_sides` / `strictly_inside` in `crates/topo/src`):
`TouchSite::EdgeEdge`, `TouchSite::EdgeInFace` (planar): fixed here.
`TouchSite::EdgeCross`: two lines crossing at a point, the touch
analysis's question at a point, not a line; kept. Ruled line sites:
refused as before, filed (above). Pass 5, pass 5′, the Boolean gate,
pass 4: already on the wedge reading. Blind spot: a reader reaching the
touch analysis through `Link::touch_on_edge` outside `TouchSite`;
grepped, only `touch_reading` (the reading's own one-order-down rung)
and test code.
