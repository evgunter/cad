---
id: a-part-is-read-by-its-feet-twice
kind: issue
title: A part beside a face is read by its feet twice, first by its own distance to the trim alone, which a turned pipe pays thousands of pieces for
status: open
priority: P1
cost: M
branch: embed/a-part-is-read-by-its-feet-once
opened: 2026-12-24
---

**Review tier: single, full, letter M** (EMBED orchestrator, 2026-12-24,
before any draw): a reading that decides whether two faces touch loses one of
its two passes, and a clear that it gave must not be lost.

**What happens.** `by_feet` (`crates/topo/src/clearance/part_distance.rs`) cuts
a part beside a face into pieces and reads it twice: first with the part's own
distance to the trim as the only thing that clears a piece, up to 2,048 pieces,
and then with the stops as well, up to 256. The first was there because a stop
cost a near run for every piece. Since PR 10325 a stop that is not beside the
piece costs a comparison, so the reason is gone.

**Measured** with the rests asked (`embed/a-piece-reads-the-stops-near-it-scratch`
at 2fa246868e, f64, eps 1e-9, opt level 1), on three pipe elbows of
`tube_along_arc` and its hollow sibling, turned 0.7 rad:

| body | both readings | the first left out |
|---|---|---|
| A, `0.01`, wall `0.002` of `0.003` | 1.22 s | 1.05 s |
| B, `0.001`, wall `0.00029` of `0.0003` | 6.71 s | 0.84 s |
| C, `0.001`, solid, `0.00001` | 6.12 s | 0.35 s |

Each slow rest is a circle on the other face's torus. The first reading takes
2,047 pieces of it, 0.37 ms each and one under its budget; the second takes 31
to 49.
