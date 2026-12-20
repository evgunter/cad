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
