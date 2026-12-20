---
id: a-sphere-against-a-torus-read-by-two-curves-splits-to-the-depth-floor-with-no-separator-margin-undecided
kind: issue
title: A sphere and a torus face, each presented by a curve along their shared edge, split to the depth floor with no separator's margin undecided, at up to 0.5 s a cell pair
status: open
opened: 2026-12-08
priority: P1
cost: M
refs: [a-failed-local-certificate-answers-split-with-no-ground]
---



## Finding

From the census of 2026-12-08 in
`a-failed-local-certificate-answers-split-with-no-ground`
(`## Measured (2026-12-08)`, instrument
`origin/embedwalk/split-ground-instrument-2`, run 48138231065). The gate's
ask (each solid against itself, depth 40, 65,536 cell pairs) is not on
main, and the instrument ports it.

Three gate asks of the ball-and-donut tests refuse
`Uncertified { arm: Departure, shared: Edge }` at the depth floor:
- `germ_sphere_torus_placements::a_ball_against_a_donut_carries_onto_the_torus_and_builds`,
  1,327 s;
- `quadric_pair_sections::a_ball_and_a_rod_against_a_donut_build_on_periodic_loops`,
  twice, 1,295 s and 1,250 s.

Each ask makes 4,929 splits, and the refusing pair is a sphere face
against a torus face along their section. On the refusing pair, read by
the recorder at each `Split` exit of `first_order`
(`crates/topo/src/injective.rs`):

- 1,655 splits have **both faces presented**, each by its curve
  (`Zero::Curve`), and **no separator's margin undecided**. Every margin
  read was decided, or none was read. `refine` is `None`, and the pair's
  extent (`extent_of`) is 0.6, not a rounding. 858 more splits have a
  side unpresented, mostly `Local` in `present_chart_in` beside a line.
- The reason changes from parent to child down to the floor. The median
  depth below which every split repeats its parent exactly is 40, so no
  reason is fixed at any depth.
- A cell pair costs 0.2 to 0.5 s to classify: 359 s over the 1,655
  both-presented splits. The straddling distance pairs beside the shared
  cell cost 0.5 s each (625 splits, 336 s).

On 2026-11-25 the same faces refused stuck-both at depth 0 in under
0.5 s: both parts were `Structural` then. Plain main does not ask this,
and the two tests take 80 s and 129 s there (run 48173439966).

Also seen, and not this row's: in the asks that do refuse at depth 0
there, a share-nothing torus pair's root distance classification costs
6 to 18 s (`a_ball_round_the_donuts_axis_passes_the_germ_mint`, 33 s on
two such pairs).

## What is needed

Trace one of these pairs cell by cell: which separators are tried on the
two curves (the carrier arm, the planes through the shared edge, the
edge's graphs, the notch), what each reads, and why none signs a piece.
Then either a reading that parts them, or a typed refusal on a ground
no smaller cell changes. That ground has to be argued, not inferred from
a reason that repeats. Not measured: whether a smaller cell ever
certifies a cell pair of this pair holding the shared edge.

## Re-measured (2026-12-20, EMBED measurement lane)

On `origin/main` `faae27bf1b` (near-run in), gate profile (dev,
opt-level 1). Probe: an ignored scratch row beside
`germ_sphere_torus_placements.rs` that builds the four unions of
`a_ball_against_a_donut_carries_onto_the_torus_and_builds` and asks
`clearance::embedded` of each solid (depth 40, 65,536 pairs), the
gate's ask. A scratch split trace was added in `clearance.rs`. Neither
is committed. `mesh`'s `quadric_pair_sections` rows were not measured.

**(1) The witness**, ε 1e-9, f64, one solid each:

| union | verdict | splits | time |
|---|---|---|---|
| ring (ball ∪ torus turned 0.7) | `Uncertified { 3v3 (Torus), 5v1 (Sphere), Edge 10v1, Departure }` | 2,170 | 597 s (562 s traced) |
| spline edge (donut ∪ moved ball) | `Uncertified { 5v7 (Sphere), 6v1 (Torus), Vertex 16v1, Departure }` | 0 | 5.4 s |
| ball ∪ donut about (1,1,0) | `Uncertified { 2v3 (Torus), 5v1 (Sphere), Edge 4v3, Departure }` | 2 | 5.9 s |
| donut ∪ ball | `Uncertified { 1v5 (Torus), 3v3 (Sphere), Edge 11v1, Departure }` | 1 | 4.1 s |

Every ask still refuses at the departure arm on a sphere/torus pair
along their section. Three now refuse at once, at depth 0 to 2, as on
2026-11-25. The ring alone walks.

**(2) What moved.** The ring's ask went from 4,929 splits in 1,327 s to
2,170 in 597 s, with the same refusal. The other three went from a walk
to the floor to an immediate refusal. Not bisected.

**(3) Cause (the ring).** Every split is a certificate split on the
departure arm at a shared edge. 1,608 go to the refusing pair `3v3`,
`5v1` at edge 10v1 (974 plain, 619 with a refine, 15 routed), and 487 to
the torus pair `2v3`, `3v3`. There are two distance splits. The refusing
pair's chain runs to pair depth 79 and closes on **one point of edge
10v1**: the last cells are torus `(u, v) ≈ (3.77144, 3.04426)` and
sphere `≈ (4.19449, 0.43945)`, about 3e-6 rad by 1.2e-5 rad. So it is no
longer a walk along the section with reasons changing parent to child.
It ends at one place on the edge, which a smaller cell does not change.
I stopped there: whether that point is a vertex of 10v1, a point where
the section curve is tangent to a chart line, or a point where the two
faces' departure vanishes was not read, and neither were the presented
states at it.

**(4) Class (c), a unit of its own**, now narrower than filed: name the
point the ring's chain closes on (its vertex or its geometry), then read
the pair there, or refuse typed on that ground. The three immediate
refusals are each to be traced on their own; whether they share it is
not determined. None of no-run-gate, the rest of an edge,
contact-depth or tier-3-keeps-no-run names a sphere/torus section.

**Same-base reading against no-run-gate (2026-12-20).** `embed/no-run-gate` head `72682e4ba2` alone, against its merge-base with main, `c91b10709d` (2026-12-13), both in the gate profile with the same scratch probes: the ring reads the same on both: `Uncertified { 3v3, 5v1, Edge 10v1, Departure }` after 2,903 splits (676 s on the base, 648 s on the branch). The lever is not its cause.

## Traced (2026-12-20, `embed/section-edge-point`, main `820041f762`)

Scratch logs in `injective.rs` (`first_order`'s presentation states,
its early refusals, and every `Unpresented::Local` site tagged), gate
profile, f64, ε 1e-9. Not committed.

**The ring's point is vertex 6v1.** Edge 10v1 is a closed NURBS section
with one vertex, 6v1. The cells the chain closes on sit 2.2e-6 from it.
At 6v1 the two faces cross at a sine of 0.88 between their normals, so
it is not a tangency of the faces. The section there runs almost along a
torus `v`-line (chart tangent `(0.040, 5.7e-5)`) and obliquely across
the sphere's chart. 6v1 is where one curve meets itself, at a straight
angle on both faces.

**The presented states there** (the 3v3/5v1 cells narrower than 1e-4):
- In 63 pairs one or both faces are `Err(Local(None))`. In every one the
  site is the same: `present_chart_in` (≈6151) → `present_curved_as`
  (≈10296), whose final `Err(unread.unwrap_or(Local))` (≈10502) follows
  `graph` (≈16587) failing on both axes, because `graph_read` (≈16653)
  returns `None`. So no cell holding 6v1 reads the section as a graph
  over either column through the vertex.
- In 35 pairs both faces are presented by the curve
  (`Zero::Curve`), and no separator parts them (the filing's "both
  presented, no margin undecided").

**The three immediate refusals share another site.** Each is
`first_order`'s stuck-together pair with no lens (≈20441, `lens`
returns `None`) at the root cell. Both faces are `Structural` at the
section's vertices where its curves meet: spline union at `{9v1, 12v1,
16v1}` against `{16v1}`, ball ∪ donut and donut ∪ ball at `{6v1, 8v1}`.
`first_order` refuses that pair at once, arguing that no smaller cell
presents it. So they are not the ring's ground (a walk to the floor on
`Local`). They are the same kind of vertex, a junction of the section's
curves on two curved faces, read by a different exit.

## Why no cell holding 6v1 presents the curve (2026-12-20, `embed/section-edge-point`)

Main `7051ca621e`+ merged; scratch tags on every `None` exit of
`graph_read`/`monotone_run` and on `present_curved_as`'s `continued`
(`~/.local/share/cad-work/p1-remeasure/probes-se2.patch`).

- At the deep cells holding 6v1, edge 10v1 (on both faces) has
  `continued = true`: `closed`, `lap` (its row does not extend past its
  span), `lattice` (deck element 0 turns on both axes). So the curve is
  already read across its own join. That is the continuation
  `[topology.tiers]` "A side" names for a straight-angle corner, here a
  closed edge meeting itself. No corner (`through`) is involved.
- `graph_read` fails at `monotone_run` on both axes. On `v` the run turns
  (the section runs nearly along a torus `v`-line). On `u` the run is
  `[…, (−0.5325, −0.5169) Positive, (−0.5169, −0.5013) None]`. The
  continued piece's `advance` is undecided.
- The undecided piece is the next lap. `Pieces::params` continues it as
  `t[i] + at(width)`, which rounds outward, so it starts one ulp below
  the span's end `s1 = −0.5168784302420323`. `ChartCurve::reduced` reads
  it as two parts: the next lap's start `[s0, s0 + 0.0156]`, with a tight
  positive `u` rate `[4.5077, 4.6238]`, and a one-ulp sliver of the
  current lap, `[s1 − ulp, s1]`. The row is a NURBS net (not
  `extends_past_span`). Over a one-ulp span `net2_rate_box`
  (`geom-brep` `pcurve_cache/rate.rs`) reads the rate "as wide as its
  difference quotient makes it", by its own comment: `u` rate
  `[−10.9, 19.9]`. The hull straddles zero, the run is not monotone, and
  every cell holding the join is `Local`.

So the reading the design asks for is there. It is lost to the lap's
rounding: a continued piece carried as a float offset re-enters the
previous lap by an ulp, and that sliver's rate is unbounded by
construction. A cell size cannot fix it, since the sliver is at the join
at every depth.

## After the exact lap (2026-12-20, `embed/section-edge-point`)

The lap fix (a run member carries whole laps and is read on its own
piece, moved by the lap's deck shift; `ChartCurve::lapped`) removes the
sliver. At 6v1 no cell is `Local` any more: all 141 deep pairs (cells
under 1e-4) have both faces presented by the curve. The ring still
refuses `Uncertified { 3v3, 5v1, Edge 10v1, Departure }`, after 2,243
splits (2,170 before; f64, ε 1e-9, gate profile). In 120 of the 141 the
only separator read is a plane (`Psi::Linear`), which signs neither face
(`sign_on` gives `None` on both). In the other 21 the shared edge's graph
separator is also offered, and it parts them. Why `graphs_of` offers the
graph in only some cells at the join is the next unit,
`embed/section-edge-graph-at-join`. The three stuck-pair unions are
unchanged.

## Why the graph separator is offered in 21 of 141 cells (2026-12-20, `embed/section-edge-graph-at-join`)

Scratch tags on `graph_pieces`' exits
(`~/.local/share/cad-work/p1-remeasure/probes-gj.patch`). In 120 of the
141 deep pairs at 6v1, the shared edge is `[(3, 1)]` (edge 10v1, with
6v1 near in 77 of them). The pair's first exit is the `over` closure's
`graph_slope(t·d, m·d)`, which fails because `d = arc_deriv(carrier,
piece)` is not one-signed. `piece` is the edge's parameters the two
faces' cells reach, `edge_piece` (≈22565). It reads a closed edge
cyclically through its seam only for a conic:
`if closed && conic && first == 0 && last == PIECES - 1`. Edge 10v1 is a
closed NURBS, so a cell pair holding its join hits pieces 0 and 63, the
hull is the whole span `[t0, t1]`, and the carrier's derivative over the
whole closed curve takes every direction. The 21 pairs where the graph
is offered and parts the faces are cells off the join, whose piece is
not the whole span.

It is the same continuation as the presentation's lap: the edge read
across its own join, here in the 3D carrier's parameters. A NURBS
carrier is not periodic in its parameter, so the cyclic run past the
seam (`piece(k)` "unwrapped past the seam by one period") needs a lap
reading of the carrier itself (`arc_enclosure`, `arc_deriv`, and the
carrier evaluations downstream of `piece`), not only the conic branch's
widening.

## The ring reads `Embedded` (2026-12-20, `embed/section-edge-graph-at-join`)

The closed edge's carrier is now read past its span by whole laps
(`injective.rs` `CarrierLaps`). `edge_piece`'s cyclic run through the
seam serves any closed edge, not only a conic, and the graph's piece,
roots, derivative and junction read through it. A curve zero's
parameters on a closed spline repeat by its span width (`Params::lap`).
The ring's one solid, asked as the gate asks it (f64, ε 1e-9, gate
profile, alone), is `Embedded` after 1,885 splits in 540 s (it was
`Uncertified { 3v3, 5v1, Edge 10v1, Departure }`, 2,243 splits). It is
pinned in the slow set by
`sweep::all germ_sphere_torus_placements::the_rings_solid_is_embedded_through_its_sections_join`
(560 s alone). The three immediate unions refuse at the root,
stuck together with no lens, before any graph is read, so this change
does not reach them. Their row,
`two-curved-faces-stuck-together-at-a-junction-of-their-section-are-refused-at-the-root-with-no-lens`,
stays open. Not re-run here: `mesh`'s `quadric_pair_sections` rows.

What remains of this row is those three unions.
