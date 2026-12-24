---
id: a-cone-and-a-taller-one-through-its-apex-run-out-of-pairs
kind: issue
title: The union of a cone with a taller one through its apex, and the taller less the cone, run out of cell pairs
status: open
opened: 2026-12-23
---


## Finding

Found on `embedgate/apex-planes` (2026-12-23), looking for a body that shows
two cones parted beside one shared ruling. The bodies are the ops of:

- the 45° cone of height 1 with its apex at `(0, 1, 0)`
  (`crates/sweep/tests/a_cone_apex_meets_a_vertex.rs`, `cone(45.0)`);
- its like of height 2 or 1.5 from the same apex, turned `0.6` about `z`
  through it.

`clearance::embedded` at `max_cell_pairs: 65_536` and the default ε, `f64`,
answers alike for both heights, on a tree that held that branch and
`embedgate/cone-corner-alone` (PR 10243):

| op | answer |
|---|---|
| ∩ | `Embedded` |
| cone ∖ taller | `Embedded` on that branch (`a_cone_less_a_taller_one_through_its_apex_is_embedded`), `Departure` without its change |
| ∪ | `Budget(Pairs)`, faces `1v5` and `5v1` |
| taller ∖ cone | `Budget(Pairs)`, faces `2v1` and `4v7` |

The two budget refusals are the same with the plane through one ruling
alone taken out of `planes_through`. With cones of equal height all but the differences are
`Embedded`, and those touch themselves where the rulings end on both rims.

**Not traced:** which surfaces the refusing faces lie on, the cell the walk
splits on, and whether a larger budget ends it. The bodies were not
validated by tier 3 beyond the Boolean's own finish.
