# EMBEDCHART — a corner whose two edges are both on the shared cell (implementer brief)

Unit row:
`work/embedchart/a-corner-whose-two-edges-are-both-on-the-shared-cell-is-read-on-no-chart.md`
(P0; on `origin/embedchart/orchestrator` until the state sync lands,
then on main).

- **Branch**: `embedchart/both-shared`.
- **Review tier: dual.** A new reading of two faces near a vertex they
  share with both its edges.

Read `briefs/trace-then-fix-common.md` (same branch) first; it binds.
Its harness pointer is stale: take the census door, departure trace
and per-site stamps from `origin/embedchart/remeasure-main-D`
(`8df5531b6`, on main `5e8870016`; `measure/remeasure-main-D.md` and
`measure/remeasure-main-D/` hold this row's per-ask detail).

## The site

`corner_of` takes exactly one wall on the shared cell; where both of
the vertex's edges are shared, `(true, true)` falls to `_ => None`, and
the pair refuses at `departure`'s both-stuck return at depth 0. The
row's table lists the witnesses (the pencil's cut caps, the grazing
plane, `rims_crossing`, `a_ruling_across`, `reach_cone_split`, the
cone-apex build test). The plane's four walls at one vertex are the
partner in `rims_crossing` and `a_ruling_across`: read it in the same
unit.

A probe in the curve-corner trace (2026-12-02) read the corner and its
run with no `past`: `a_ruling_across` turned (17 `Embedded`), and where
both faces then ran over the same arcs they ended unparted, since
`graph_of` refuses two running faces (`(Some(_), Some(_)) => return None`).
So the unit has two parts: the corner read on every chart, and the
parting of two faces that run over the same two arcs out of `V`.

## Fence and couplings

- **Every chart.** EMBEDCONE's
  `work/embedcone/a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading.md`
  is the same site on a cone. EMBEDCONE is not active; read the
  both-shared case on every chart, cone included, and close that row
  in your PR if your rows cover it (say so in the body). Do not touch
  `one_conic`'s quarter/half-turn statement problem
  (`two-arcs-of-one-ellipse-stated-a-quarter-turn-apart-are-not-one-conic`,
  EMBEDCONE, parked): a straight angle `one_conic` cannot confirm is
  read without `one_conic` or refuses typed, not by fixing it.
- **Not the lens.** Where the two faces are tangent at `V` (they share
  two curves and their carriers' normals agree there), the corner is
  the lens: it already refuses
  `Uncertified { shared: Vertex(V), arm: SecondOrder }` and its reading
  waits on EMBEDCORNER's PR 8097. Your reading must keep that refusal
  exactly (the row `a_nodes_corners_hold_and_its_lens_refuses` pins it).
  The parting you build is first order: the two faces' angle along each
  shared arc, decided off zero at `V`.
- **Live siblings on `injective.rs`:** PR 8073 (`embedchart/fold-back`,
  `graph_read`'s fall-through and its `th.stops` guard), PR 8108
  (`embedchart/sphere-split-cost`, `present`'s pose arm), PR 8097
  (`embedcorner/tied-vertex`), PR 8075 (`embedcorner/past-corner`), PR
  8062 (`embedcorner/short-other-edge`). Your sibling on this track is
  `embedchart/vertex-curves` (the vertex-alone corner of two curves,
  `vertex_corner`). Merge main as these land.
- **Design question.** If parting two faces running over the same arcs
  needs an argument the existing shared-edge parting does not give (it
  changes what "embedded" certifies, or reads a DESIGN clause in a new
  way), finish the corner reading, pin the parting refusing at a named
  exit, and report the question; do not decide it.

## Done

The common brief's "What must hold" and "Report", plus: the census
before and after on every witness in the row's table (no `Crosses` or
pinned refusal to `Embedded`), and the pencil row
`a_cap_joining_arcs_of_two_ellipses_holds_above_its_cuts_and_refuses_below`
re-pinned (and renamed) to whatever truth the fix makes.
