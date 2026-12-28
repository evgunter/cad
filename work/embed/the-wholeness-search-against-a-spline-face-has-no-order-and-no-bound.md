---
id: the-wholeness-search-against-a-spline-face-has-no-order-and-no-bound
kind: issue
title: the wholeness search reads no key and no foot bound against a spline face: its order falls back to widest-first, and no row reads it
status: open
opened: 2026-12-17
priority: P2
cost: M
---

Found by both delta-2 reviews of `embed/near-run` (PR 8408), by inspection (fix pass 3, item 8).

`crates/topo/src/clearance/part_distance.rs:959`, `a_point_clear_of`: the search orders its live cells by the floor a station on the face stands at from the other face's carrier (`carrier_floor`, `:145`), and bounds each cell from above by its foot on that carrier (`stands_within`, `:1114`). Both need the other face's carrier in closed form (`carrier_distance::distance`: a plane, a sphere, a cylinder or a ring torus). Against a spline face `carrier_floor` reads `0` and `stands_within` reads unbounded. So every on-face key is equal and the order falls back to widest-first, and no cell is dropped by the bound. The search then stops only at a witness, at the `f64` grid or at `WITNESS_CELLS`.

That is sound. A spline pair never clears without a witness: a witness is a station read clear of the face, and every other stop refuses. So what the count can decide there is a refusal at the budget (`WitnessCells`), never a clearance. A spline face whose every point stands within the band of another refuses `WitnessCells` rather than as within the band, and a face past the band whose witness is found late refuses where it should clear. No row builds a face with no part beside a spline face, so neither is measured.

**Why P2.** What the count can get wrong here is a refusal, never a clearance. The search fails safe: a body it should certify may refuse (a false refusal, which costs work, not soundness), and a body it should refuse never certifies.

**What it blocks.** `no-run-gate` (PR 8537, `work/embed/no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question.md`) takes the run out of the first-order arms. It is the first unit after which the asks alone refuse an in-band pair on those arms. That unit must check whether its arms reach a spline pair, and if they do, measure this row: a refusal at the count there would stand as the verdict.

Owed: a fixture of two spline faces sharing an edge, one cap past the band and one within it; what the search reads on each; and, if the count decides there, a bound from above for a spline carrier (its control net's support, say).
