---
id: embedcone
kind: program
title: EMBEDCONE — a cone face in the embedding question: its apex, the rulings two faces share through it, and a cut cone's section arcs
status: active
opened: 2026-12-01
group: api/assembly
prefix: embedcone/
tag: (EMBEDCONE orchestrator)
paths: [crates/topo/src/injective.rs]
keep_out: [cut from EMBED on 2026-12-01 because EMBED stood at 46 against its budget of 30 - along the seam of which face a reading presents that cut EMBEDCORNER and EMBEDCHART and EMBEDSMOOTH on 30 Nov - EMBEDCONE a cone face and its apex and a cut cone's section arcs - the rows moved by git mv with ids unchanged, EMBED keeps the levers and margins, the facts read from tier 3's verdict, the both-stuck return (embed/stuck-typing) and everything in flight, all five tracks share crates/topo/src/injective.rs by design (work/README.md: two open programs may claim one path), the cone unit's own row (curved presentation of plane and cylinder images) and a line corner's leaving (leaves_line) are EMBEDCHART's and EMBEDCORNER's, EMBEDWALK owns the walk (clearance.rs) and a face's window and EMBEDGATE the gate - run scripts/work.py territory on your branch and announce the seam in the PR]
---
**A cone face in the embedding question.** `crates/topo/src/injective.rs`
decides, for one cell pair, whether two faces are apart, by presenting
each face in the cell. This track owns what those presentations do on a
cone: a cell at or near the apex, two faces that share the rulings
through the apex, a cone cell beside a ruling short of the apex, and the
section arcs a plane cut leaves on a cone's wall and on its cap. It also
owns the cone's extent at the apex (`face_extent`'s nappe check) and the
crossings at an apex that no body pins yet.

**What a full revolve builds.** A full revolve's wall is ONE band, with
one wrap edge where its ends meet. A cut through the wall alone
therefore has one closed ellipse as its section, and a cut that runs
out through a cap has its section arc on the wall cut in two by the
wrap edge, so the wall and the cut cap share two arcs of one conic and
the vertex between them. Several rows here were filed against a wall
built as two half-cones, which is no longer built; their first step is
to re-measure on main.

**What the cone unit reads.** EMBED's cone unit (PR 7605) comes to main
with EMBED's third landing. On a cone it reads a section ellipse's
focal image (a `geom_brep::Pcurve::FocalSection` row) where it leaves a line corner, and it
gives a face holding a focal row its extent. It adds no curved
presentation: the arc read as a curve on the cone's chart (the focal
form of `present_curved`) is on branch `embed/cone-form`, and
`a-cones-section-arc-is-presented-as-a-curve-by-no-reading` says what
landing it needs.

**A rule this track inherits.** A check that only refuses may stand on
unit rows. An arm that certifies lands with a body whose verdict rests
on it and a crossing body beside it, on a body that does not refuse
before the crossing is reached.

The measure is EMBED's: the per-solid census through the gate on
`origin/embed/gate-measure`, and the tour walk (`cargo run --example
embed_walk`). Every body row is asked as built, turned about a generic
axis, a hundred units out, mirrored across a generic plane, and on
non-dyadic coordinates, at both scalars, or pinned refusing at a named
exit.

Two cautions. Main's `topo::mirror_body` carries no pcurve rows, so a
mirrored fixture completes its image's rows
(`topo::test_support::completed`, or the suite file's `mirrored_across`
helper), or every pair refuses. The conic-centre census
(`scripts/conic_centre_census.py --check`, fed the gate's clippy JSON as
`ci.yml` does) is not run by `scripts/run-gates.sh`, so it goes on every
merge list.

Slate and order: `plan.md`.
