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
