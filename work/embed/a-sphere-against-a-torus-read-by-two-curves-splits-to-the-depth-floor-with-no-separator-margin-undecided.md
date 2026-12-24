---
id: a-sphere-against-a-torus-read-by-two-curves-splits-to-the-depth-floor-with-no-separator-margin-undecided
kind: issue
title: A sphere and a torus face, each presented by a curve along their shared edge, split to the depth floor with no separator's margin undecided, at up to 0.5 s a cell pair
status: closed
closed: 2026-12-23
pr: 9827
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

## The ring at its section's join (2026-12-20, `embed/section-edge-point`)

Traced on main `820041f762` and the PR's heads, with scratch logs in
`injective.rs` (presentation states, `Unpresented::Local` sites, the
exits of `graph_read`, `monotone_run` and `graph_pieces`), gate profile,
f64, ε 1e-9. None of it is committed.

**Where the ring's walk ends.** The ring's union (`ball0 ∪ ring`) refuses
`Uncertified { 3v3 (Torus), 5v1 (Sphere), Edge 10v1, Departure }`. Its
deepest cell pairs close on vertex 6v1, the one vertex of the closed
spline section 10v1, where that curve meets itself. The faces cross
there at a sine of 0.88, so it is no tangency. The section runs nearly
along a torus `v`-line there.

**Why no cell holding 6v1 was presented.** Edge 10v1 is read across its
own join (`present_curved_as`'s `continued`: closed, lap, lattice, deck
0). `graph_read` failed at `monotone_run` on both columns. On `v` the run
turns. On `u` the member a lap on was undecided. `Pieces` carried that
lap as a float offset, `t + width`, which rounded one ulp below the
span's end, so `ChartCurve::reduced` read a one-ulp sliver of the lap
before beside the next lap's start. The row is a NURBS net, and
`net2_rate_box` over one ulp is its difference quotient. The sliver's `u`
rate was `[−10.9, 19.9]`, wide, against `[4.5077, 4.6238]` on the next
lap's start. The hull straddled zero, so every cell holding the join was
`Local`, at every depth.

**What this PR changes.** A run member carries its laps as an integer,
and every reading derives from one place (`injective.rs` `Lap`,
`ChartCurve::lapped`). At 6v1 no cell is `Local` now: all 141 deep pairs
have both faces presented by the curve. The ring still refuses at the
same pair (2,243 splits). In 120 of the 141 pairs the only separator read
is a plane, which signs neither face. In the other 21 the shared edge's
graph separator is offered, and it parts them. The graph was missing at
the join because `edge_piece` read a closed edge cyclically through its
seam only for a conic, so a closed spline's piece at its join was its
whole span.

**The graph at the join (`embed/section-edge-graph-at-join`).** A closed
edge's carrier is read past its span by whole laps (`CarrierLaps`).
`edge_piece`'s cyclic run through the seam serves any closed edge, and
the graph's piece, roots, derivative and junction read through it. A
curve zero's parameters on a closed spline repeat by its span width
(`Params::lap`). The ring's one solid, asked as the gate asks it (f64,
ε 1e-9, gate profile, alone), is `Embedded` after 1,885 splits in 540 s.
It is pinned in the slow set by
`sweep::all germ_sphere_torus_placements::the_rings_solid_is_embedded_through_its_sections_join`.
At ε 1e-12 it had no answer after 2 h 27 min and 6.8 GB (2026-12-24, on
PR 10135's head, two others beside it at first), when it was killed for
memory.

What remains of this row is the three unions that refuse at the root
(`two-curved-faces-stuck-together-at-a-junction-of-their-section-are-refused-at-the-root-with-no-lens`).

## Closed (2026-12-23, PR 9827)

Two of the three read `Embedded` whole: ball ∪ donut about (1,1,0) after
5,538 splits, donut ∪ ball after 5,530. With the ring's, no union here
walks to the depth floor. The spline union (donut ∪ moved ball) is still
`Uncertified`, at vertex 12v1 and by another cause, held by
`embedchart/a-shared-section-edge-running-on-along-an-unshared-one-at-a-straight-angle-is-read-by-no-run-on-a-sphere`
and the rows it names. The cost of such a walk is
`embedwalk/every-cell-of-a-walk-restricts-an-edges-net-again-and-most-of-a-section-pairs-time-goes-there`.
