---
id: a-pair-whose-extent-no-rate-can-lever-past-the-threshold-is-halved-to-the-depth-floor
kind: issue
title: A pair whose extent no rate can lever past the departure threshold is halved to the depth floor
status: closed
opened: 2026-12-07
closed: 2026-12-24
pr: 8537
priority: P1
cost: M
---


## Finding

`parts` (`crates/topo/src/injective.rs`) decides a separator's parting
on the rate levered at the pair's extent (`extent_of`, the lesser of
the two faces' runs from the shared edge, a fact of the faces read off
`Facts`, the same in every cell). Where that extent is a rounding, no
rate a separator can read clears `SELF_INTERSECTION_DEPARTURE`, at any
depth. The walk still splits the pair, and every pair along the edge,
down to the depth floor, and only then refuses.

Receipts, on main with the departure probe (`clearance::embedded` of
each op's solids at the gate's budget):

- The tube through the ball
  (`a_closed_conic_in_the_partners_face::a_tube_through_a_ball_across_its_wrap_edge_builds_every_op`),
  `A ∖ B` to depth 40 (run 47914614481): **12,889 splits, 1,932 s**
  per solid, then `Uncertified { Departure, Edge }`. Along the shared
  edge the extent is **1.1e-16**. At depth 39 a plane through the cell
  signs the two faces apart at a rate of about 0.6 on each side
  (`ra(APositive[6.009e-1,6.032e-1],ANegative[6.050e-1,6.106e-1])`),
  and `parts` levers that at **1.34e-16** (`parts[1.339e-16,1.348e-16]N`).
- The same op's ∩ asks (extent 0 to 1.4e-17; run 47904538468) and the
  ringed wall's ∩ and `B ∖ A` asks (`a_ringed_wall_divided_by_a_carried_chord`,
  extent 0 or 2.8e-17; run 47929651305) read the same way at a
  depth-14 cap.

The extent is a rounding there because each pair holds a face bounded
by one closed edge that is no conic, which has no spanned run. That is
the other fix, (a):
`work/embed/a-face-bounded-by-one-closed-spline-edge-has-no-spanned-run.md`
(EMBED). It would let these pairs certify. This row is (b): the walk
refusing such a pair at once, wherever an extent too small to lever
past the band remains.

## A design fork

This must be weighed by designers before it is implemented. Not
every arm that can certify a pair reads this extent. The carrier arm
and the planes through the cell lever at it. Whether the graph
separator, the tie, the notch and the lens's pencil do, and so which
of them an early refusal would cut off, is the question. An early
refusal that cut off an arm which certifies at some depth would
refuse a body that exhaustion certifies. That is an over-refusal, never
a wrong `Embedded`, but it moves what the walk promises.

## Measured (2026-12-08): its share of the gate's refusing cost

From the census in `a-failed-local-certificate-answers-split-with-no-ground`
(`## Measured (2026-12-08)`, run 48138231065), on the gate lane's
population with the gate's ask ported:

- **The asks.** Two asks of
  `quadric_pair_sections::a_ball_and_a_rod_against_a_donut_build_on_periodic_loops`,
  a sphere face against a torus face along their section, with the
  pair's extent 1.1e-17 and 2.8e-17. Each refuses at the depth floor
  after 26,686 splits and 3,381 to 3,515 s.
- **Its share.** 53,208 of the population's 82,421 refusing splits
  (65%) and 6,895 of its 10,880 refusing seconds (63%) are this class.
- **From the root.** It is present from the pair's first touching split
  (depth 0), and 51,658 of its 52,354 both-presented splits repeat their
  parent's reason exactly.
- **The margin.** Its last undecided margin is decided zero: the levered
  parting, about 1e-16, is under the band's zero threshold.

The arms that do not lever at the extent are those this row's fork
names: a `Departs::Clear` reading in `read_apart`, a `Vacuous` cell,
`tied_apart` and the lens's `pencil`. The census lists them.

## Parked (2026-12-08, EMBEDWALK orchestrator)

No design fork is needed here: Ev has already ruled on the lever. On PR 8452 (2026-12-06), `[topology.tiers]` was re-aimed so that "no length gates a cell's certificate".
- Each boundary part that does not meet what the faces share is asked its distance to the other face.
- A face with no such part, like the ball's cap bounded by one closed edge, is asked the distance of its farthest point.

EMBED's unit `the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs` (PR 8408, in flight) builds those asks and takes out the extent lever this row's pairs fail on.

This row waits on that unit. When it lands, re-run the split-ground census (`embedwalk/split-ground-instrument-2`, or its successor on the new reading) on the ball-and-donut asks, then either close this row or re-scope it to what still reaches the floor.

## Re-parked (2026-12-20, EMBED orchestrator)

PR 8408 landed the asks, but it kept main's certificate gate and the extent lever this row's pairs fail on. `no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question` (PR 8537) takes the lever out, so the row now waits on that. Re-run the split-ground census there, as above.

## Closed (2026-12-24)

No rate is levered at the pair's extent any more, so no pair is held to
the depth floor by one. The bodies this row and
`a-face-bounded-by-one-closed-spline-edge-has-no-spanned-run` measured
read `Embedded` with PRs 8537 and 8634 in. The split-ground census was not
run again. What still runs to the budget beside a near-tangent contact is
refused by another reading
(`a-pair-refused-beside-a-near-tangent-contact-walks-to-the-pair-budget`).
