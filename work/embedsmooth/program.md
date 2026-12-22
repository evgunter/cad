---
id: embedsmooth
kind: program
title: EMBEDSMOOTH — faces the embedding question meets with no crease to read: tangent seams, fillet bands, and free-form (spline) faces
status: active
opened: 2026-11-30
group: api/assembly
prefix: embedsmooth/
tag: (EMBEDSMOOTH orchestrator)
paths: [crates/topo/src/injective.rs]
keep_out: [cut from EMBED on 2026-11-30 after Ev asked in chat whether EMBED (85 against 30, about a third of the board's P0 rows) could be split so its P0 rows are worked in parallel, along the seam of which face a reading presents - EMBEDCORNER a plane face's boundary, EMBEDCHART a curved face on its chart, EMBEDSMOOTH a face met with no crease - the rows moved by git mv with ids and bodies unchanged, EMBED keeps the levers and margins, the facts read from tier 3's verdict, and cones and apexes for now, all four tracks share crates/topo/src/injective.rs by design (work/README.md: two open programs may claim one path), EMBEDWALK owns the walk (clearance.rs) and EMBEDGATE the gate - run scripts/work.py territory on your branch and announce the seam in the PR]
---
**Faces met with no crease to read.** `crates/topo/src/injective.rs`
decides, for one cell pair, whether two faces are apart, by presenting
each face in the cell. Where two faces meet tangentially, or a face is
free-form, there is no crease for a corner or a chart side to read.
This track owns the departure's reading across a `Seam` (the
second-order arm and the touch concession), the fillet bands that meet
their supports at a tangent seam, and the presentations of a spline
chart.

It builds on what EMBEDWALK left on its tangent-seam row: EMBEDWALK's
PR 7786 narrowed a torus face's walk window to its chart rectangle, and
three pinned `Interval` refusals of
`the-filleted-drum-at-interval-refuses-on-a-straddling-rate-at-its-tangent-seam`
then hold (the row's last evidence section). The spline rows came from
EMBEDWALK's trimmed free-form window (PR 7787). Slate and order:
`plan.md`.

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
