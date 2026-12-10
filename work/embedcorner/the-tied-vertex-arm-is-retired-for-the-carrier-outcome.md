---
id: the-tied-vertex-arm-is-retired-for-the-carrier-outcome
kind: issue
title: tied_parted, tied_side and tied_apart are retired for the carrier arm's second-order outcome (Ev, PR 8191)
status: closed
opened: 2026-12-04
priority: P1
cost: M
closed: 2026-12-06
---


## Ruling

Ev, PR 8191 (2026-12-04): a tied vertex is read at second order through
one face's carrier (`tied_corner`, the carrier arm's outcome), and
`tied_parted` is retired: "nice to be able to unify and remove
tied_parted as another implementation of a similar thing".

## What it needs

Stacked on PR 8191 (`briefs/carrier-outcome.md`, phase 2):
1. With `tied_parted` disabled by a TMP mutant, run the census door.
   Every pair `tied_parted` certifies on main must still be certified by
   the carrier outcome: the 42 measured before 8190, and 8190's Through
   moves (the boss over a hole, 56 asks).
2. Where the carrier outcome fails a pair, keep `tied_parted` for
   exactly those and file why.
3. Otherwise delete `tied_parted`, `tied_side` and `tied_apart`, narrow
   `Tie` to what the outcome reads (`edges`, `arm`), and retire or
   re-point their rows (`mod tied_rows`).

Whether the carrier outcome must read a side through the vertex
(`Zero::Through`) as two arms is answered in 8191's body from the
census with `tied_parted` disabled.

## Measured at phase 1 (PR 8191): the carrier outcome reads none of `tied_parted`'s pairs

On `embedcorner/closed-curve-vertex-alone-measure`, the five census tests
where `tied_parted` certifies, re-run with it disabled (`TMP_MUT=notied`;
`measure/closed-curve-vertex-alone/census-notied.txt`):
- `a_boss_over_a_hole_by_pose`: 72 asks `Embedded` → `Vertex(…) Departure`;
- `a_plane_tangent_to_a_hole_keeps_its_tied_vertices`: 4 of 7;
- `a_solid_holding_a_tied_vertex_is_read_at_second_order`: 4 (the test
  stops at the first);
- `wedge_end_doors::a_plane_tangent_to_a_hole_answers_every_op`: 1 of 6;
- `wedge_end_doors::the_moved_tie_fact_matches_a_fresh_read_of_the_image`: 1 of 4.

The carrier outcome is asked on every such corner and refuses each one
(`agrees = false`, 1750 reads). The reason is geometric, not a guard: at a
plane tangent to a hole, each face meets the other's carrier along a
whole line through the vertex (the cylinder's ruling lies on the plane;
the plane's tangent line on the cylinder: `TMPP1`, sine 0 and κ 0 along
the ruling). No carrier signs the other face off its zero, so no carrier
reading parts the pair; the plane of the tie's ray and parting does.

So by the designers' rule (keep `tied_parted` exactly where the carrier
outcome fails) it is kept for every pair it reads today, and nothing is
retired. Whether to retire it is back with the ruling. Reading a side
through the vertex (`Zero::Through`) against a carrier would not change
this: the corners fail at `Zero::Point` already.

## Closed (PR 8191): superseded

Ev re-ruled on 2026-12-06: one vertex reading, and the carrier outcome
does not land. The tie reading (`tied_parted`,
`crates/topo/src/injective.rs:1812`) is extended to a curve through
the vertex (`tied_curve`, `:2010`) and to the same-side case
(`opening`, `:1868`). Nothing is retired.
