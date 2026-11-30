---
id: embedcorner
kind: program
title: EMBEDCORNER — a plane face's boundary read in a cell: its corners, the edges that run on through them, and the plane that parts two wedges
status: ready
opened: 2026-11-30
group: api/assembly
prefix: embedcorner/
tag: (EMBEDCORNER orchestrator)
paths: [crates/topo/src/injective.rs]
keep_out: [cut from EMBED on 2026-11-30 after Ev asked in chat whether EMBED (85 against 30, about a third of the board's P0 rows) could be split so its P0 rows are worked in parallel, along the seam of which face a reading presents - EMBEDCORNER a plane face's boundary, EMBEDCHART a curved face on its chart, EMBEDSMOOTH a face met with no crease - the rows moved by git mv with ids and bodies unchanged, EMBED keeps the levers and margins, the facts read from tier 3's verdict, and cones and apexes for now, all four tracks share crates/topo/src/injective.rs by design (work/README.md: two open programs may claim one path), EMBEDWALK owns the walk (clearance.rs) and EMBEDGATE the gate - run scripts/work.py territory on your branch and announce the seam in the PR]
---
**A plane face's boundary read in a cell.** `crates/topo/src/injective.rs`
decides, for one cell pair, whether two faces are apart, by presenting
each face in the cell. This track owns the presentations of a plane
face's boundary: `present_plane` and its corners, the two pieces a
corner is read as (`pieces`, `two_edges`), a cell beside a curved
edge (`beside_curve`), a line corner's leaving (`leaves_line`), a cell
outside a plane face (`vacuous` there; beside a curved chart's corner it
is EMBEDCHART's), the quadrant at a vertex shared alone,
and the plane that parts two wedges (`planes_through`).

It builds on two of EMBED's units.
`a-plane-faces-corner-that-is-not-strictly-convex-is-read-at-no-depth`
(PR 7627, `embed/corner-pieces`) reads a plane face's corner as two
pieces about the ray between its edges; it is reviewed twice and goes
into EMBED's landing branch `embed/wave3-land`, and this track stacks
on that branch rather than wait for it to merge.
`a-cell-whose-side-lies-a-rounding-off-a-curved-edge-reads-local-at-every-depth`
(the lune unit) has landed. Slate and order: `plan.md`.

The measure is EMBED's: the per-solid census through the gate on
`origin/embed/gate-measure`, and the tour walk (`cargo run --example
embed_walk`). Every body row is asked as built, turned about a generic
axis, a hundred units out, mirrored across a generic plane, and on
non-dyadic coordinates, at both scalars, or pinned refusing at a named
exit.

Two cautions learned this week. Main's `topo::mirror_body` carries no
pcurve rows, so a mirrored fixture completes its image's rows
(`topo::test_support::completed`, or the suite file's `mirrored_across`
helper once EMBED's landing is in), or every pair refuses. The
conic-centre census (`scripts/conic_centre_census.py --check`, fed the
gate's clippy JSON as `ci.yml` does) is not run by
`scripts/run-gates.sh`, so it goes on every merge list.
