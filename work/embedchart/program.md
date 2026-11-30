---
id: embedchart
kind: program
title: EMBEDCHART — a curved face read on its chart: the zeros its clips give, a shared vertex on the chart's sides, and corners of two curves on a sphere, torus or cylinder
status: ready
opened: 2026-11-30
group: api/assembly
prefix: embedchart/
tag: (EMBEDCHART orchestrator)
paths: [crates/topo/src/injective.rs]
keep_out: [cut from EMBED on 2026-11-30 after Ev asked in chat whether EMBED (85 against 30, about a third of the board's P0 rows) could be split so its P0 rows are worked in parallel, along the seam of which face a reading presents - EMBEDCORNER a plane face's boundary, EMBEDCHART a curved face on its chart, EMBEDSMOOTH a face met with no crease - the rows moved by git mv with ids and bodies unchanged, EMBED keeps the levers and margins, the facts read from tier 3's verdict, and cones and apexes for now, all four tracks share crates/topo/src/injective.rs by design (work/README.md: two open programs may claim one path), EMBEDWALK owns the walk (clearance.rs) and EMBEDGATE the gate - run scripts/work.py territory on your branch and announce the seam in the PR]
---
**A curved face read on its chart.** `crates/topo/src/injective.rs`
decides, for one cell pair, whether two faces are apart, by presenting
each face in the cell. This track owns the presentations of a curved
face on its chart: `present_chart`, the clips of a chart rectangle,
`zero_of` and its `Zero` (`Side`, `Point`, `Through`), a cell outside
the face beside a chart's corner (`vacuous` there; on a plane face it
is EMBEDCORNER's), the run
through a vertex (`through_read`), and the iso circles (`iso_circle`,
`iso_is_circle`). Cones and apexes are not this track's: they stay on
EMBED until its cone unit (PR 7605) is decided.

It builds on EMBED's unit
`a-shared-vertex-the-chart-holds-on-one-clip-only-reads-no-zero`
(PR 7464, `embed/clip-vertex`), which reads a side through a vertex
and is in `origin/embed/wave3-land` (tip `711248214a`). This track
stacks on that branch rather than wait for it to merge. Slate and
order: `plan.md`.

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
