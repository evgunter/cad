---
id: nothing-checks-a-stuck-parts-locus-against-what-a-smaller-cell-reads
kind: issue
title: Nothing checks a stuck part's locus against what a smaller cell reads: most Structural sites are pinned by kind, not by where
status: open
opened: 2026-12-01
priority: P3
cost: M
---


## Finding

From the review of PR 7974 (`embed/stuck-typing`, 2026-12-01), finding
m-1, and the lane's own sweep.

`Unpresented::Structural` carries where a part is stuck (`Stuck`:
vertices, an edge, the whole face), and `departure` refuses a pair
without a split where two loci meet (`stuck_together`). That refusal is
exact only if every site's locus is TRUE: every cell of the face near
it is unpresented against the partner. The PR's sweep showed that every
site HAS a locus (the compiler found them). Nothing shows each locus is
right:

- 24 unit assertions in `crates/topo/src/injective.rs` go through the
  test helper `Read` (`Structural(_) => Read::Structural`) and accept
  any locus. Carrying the locus in `Read` means finding each of the 24
  by its own failure; not done in that PR.
- Sites with no row that asserts their exact locus: `present`'s
  approximated carrier (`Face`); `sheets`' cell with no finite turn
  count (`Face`); `present_chart`'s line with no place (`Edge`) and its
  apex with no one nappe (a vertex); `present_plane` handed no plane
  (`Face`); `present_plane`'s spike (a vertex, asserted through `Read`
  and through `departure`'s answer only); `present_curved`'s and
  `present_wall`'s span that is not finite (`Edge`);
  `present_line_corner`'s line with no place (`Edge`);
  `present_vertex_corner`'s lean (a vertex); `leaves_line`'s reflex
  rate at the vertex (a vertex); the past curve in `stuck` (a vertex);
  and the readings combined in `present_curved` and `present`
  (`Stuck::meet`).
- Sites that are pinned exactly: `face_extent`'s two (`Face`);
  `unread(edge)` (the shared seam at an end; the line unread in every
  pose); the posed corner no chart reads; `beside_curve`'s unread
  corners; the meridian corner and the reflex line corner;
  `leaves_graph`'s reflex and `line_onward` (their rows name the
  vertex).

**What exists.** The reviewer's mutant M12 (every `Vertices` locus
answers no vertex of the cell) reddens 4 unit rows and 2 suite rows:
the loci are load-bearing in aggregate. No mutant or row checks one
site's locus against what a smaller cell holding it reads. The lane's
census measurement did that for the sites the cone census reaches
(`beside_curve`'s unread corner: 187 of 187 surviving refusals had
their common vertex both-stuck in every sub-pair to the search bound;
edge and face loci: 10 asks), with a scratch instrument that is not in
the tree.

## What is needed

A check that can stay: for a cell typed stuck at a locus, the smaller
cells holding it are asked and none is presented (a unit row per site
on a fixture that reaches it, or one generated sweep over the unit
fixtures). A site whose locus is too large refuses a pair a split would
decide; one too small costs a walk to the depth floor. Neither is a
wrong `Embedded`.

**Not taken in PR 7974, noted here:** `Stuck::Edge` holds an index into
the face's boundary, as `Near` does throughout; an edge key would let
two faces' loci be compared without their boundaries.

## A wiring no row pins: `present`'s use of `stuck_in_both` (the delta re-read of PR 7974)

The reviewer's mutant M15 (in `present`, a posed `Structural` answers
`Err(stored)`, the stored chart's locus kept whatever the poses say)
SURVIVES every row. `a_face_stuck_in_its_chart_and_in_its_poses_is_stuck_where_both_are`
calls `stuck_in_both` directly, so it pins the combination and not
that `present` uses it.

No fixture was built, by the lane or the reviewer. `present_posed`
types `Stuck::Vertices` only (the vertices of the cell on the shared
cell at which no chart of the face reads the corner, `unread_corners`,
any number of them since PR 8404), so a fixture needs a sphere face whose STORED chart
types `Edge(e)` in a cell (a shared curve no presentation reads, or a
line with no place) while a pose types an unread corner at a vertex
off `e`, where the two have no common part and the answer is `Local`,
or at a vertex that ends `e`, where it is that vertex and not the edge.
