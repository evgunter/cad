---
id: a-spline-shared-edge-is-read-from-its-own-arc-so-a-run-along-it-counts
kind: issue
title: A spline shared edge is read from its own arc, so a face's run along it counts as its lever
status: closed
opened: 2026-11-24
priority: P1
cost: M
branch: embed/spline-locus
closed: 2026-12-06
pr: 8395
---


## What is read

The embedding question levers a pair's parting at how far the narrower
face runs from what the two share, measured across it. For a line or a
circle the shared locus is the whole carrier, so a face's run along the
edge is no distance from it; an ellipse and a spiric oval are read over
their whole turn. A spline (`Curve3::Nurbs`, `Curve3::Periodic`) is
read over the edge's own span (`geom_brep::extent`'s `Locus::of`,
`crates/geom-brep/src/extent.rs`): the locus is the edge's arc, and a
boundary station past the arc's end, along the curve's continuation,
reads its distance to the arc's end as run. That is the over-read
`work/honeone/the-wedge-reach-counts-a-faces-run-along-its-edge.md`
names for the wedge's reach, retired for lines and circles by
`the-embedding-question-reads-tier-3s-class-and-the-pairs-extent-from-the-verdict`
and left for splines.

**It is permissive**: a longer lever certifies a pair a shorter one
would refuse.

## What is measured

On `embed/verdict-read` before its second merge (PR 7666), counted by
an instrumented build: 19 rows of
`crates/sweep/tests/self_intersection_proves_injectivity.rs` and the
tour's walk read spline loci (924 and 520 readings). Not measured:
whether any of those edges' spans stop short of their carrier's domain
(where the span is the whole domain the arc is the whole curve and
nothing is over-read), and whether any verdict or receipt moves when
the whole carrier is read. A probe that prints each spline locus's
span beside its carrier's domain is written
(`Locus::of`, one `eprintln!` in the spline arm); its run is below.

## What would close it

Read a spline's locus over its carrier's whole domain where that is
bounded and covered, or bar a station past the arc's ends from the
run; then the count above, and the suite and the walk for any verdict
or receipt that moves.

## 2026-12-06: measured, and read whole (`embed/spline-locus`)

**Measured**, on `embed/conic-run` at `92fa2768cc`, by the probe above
(one `eprintln!` per spline locus: its span beside its domain, and the
run read against the arc, against the whole domain, and by 4001 even
samples of each):

- `self_intersection_proves_injectivity.rs`, whole file, slow set
  included: 932 spline readings in 20 rows, every one a `Nurbs` whose
  span is its domain. None is over-read.
- the tour's walk (the `demo-tour` binary, as
  `eps_regression::tour_runs_green_at_default_eps` runs it): 768
  readings, all `Nurbs`; 32 (16 edges, two faces each) on spans short
  of the domain by 0.36 to 0.75 of it, all on the spout's seams in the
  spout-and-pot join, where the union cuts the loft walls at the belly.
  On 4 of those edges the arc alone reads the wall's far stations 8 to
  12% past the carrier (the wall's cut boundary runs beside the seam's
  continuation inside the belly); on the other 12 the farthest station's
  foot is inside the span and the arc and the carrier read alike.
- No `Periodic` locus in either population.

**Landed**: `Locus::of` names every kind's locus in one roster: a
clamped spline is pieced over its domain as held and a periodic one
over its base turn, whose ends are held points (any one period is the
whole loop), and the cover-by-cover reference cuts the same span.
Reading the whole carrier is the conservative choice, a lever no
longer than the arc alone reads; that the carrier is where the two
walls' surfaces meet past the cut is so of the seams measured and
checked by nothing.

**Rows**: `extent::tests::a_strip_along_a_spline_runs_its_width_from_a_short_arc_of_it`
(a strip 0.05 wide on a clamped and on a periodic spline, read from a
short arc, at `f64` and `Interval`; the arc alone read 3.73),
`a_station_in_a_splines_plane_reads_its_distance_from_the_whole_curve`
(a station inside the curve's hull, which a whole-net reading reads
as nothing: a clamped wave, and a periodic hoop as built and run back
from arcs in, past and before its base turn, at both scalars) and
`a_strip_on_an_uncut_spline_foot_runs_its_width_to_the_bit` in the
fast set; the tour's
`teapot::spout_union_runs::the_spout_unions_seams_run_from_their_whole_carriers`
(the 32 kept runs against their stations sampled along the whole
carrier) in the tour's nightly set, 412 s alone at `ci-tour`, beside
the spout union's other rows. The `Periodic` arm is otherwise dead in
both populations.

**What moved**: before and after on the same base, the sweep file at ε
1e-9, 1e-6 and 1e-12 moved no reading, verdict or printed line (the
three Interval rows the base fails at 1e-9 excluded by name, and the
same seven rows red at 1e-12 before and after). The tour's walk stays
green with its printed output unchanged; exactly its 32 short-span
runs moved, down 0.2% to 11.2%: on the 4 over-read edges 8.2 to 10.7%
is the locus and 0.4 to 0.6% is cover fatness (64 pieces over the
whole domain are coarser than 64 over the arc), and on the other 12
the 0.2 to 0.5% is fatness alone.

**Residue, not this unit's**: a face running on past a clamped
spline's domain end reads its distance to the curve's end
(`a-face-past-a-clamped-splines-domain-end-reads-its-distance-to-the-curves-end`).
