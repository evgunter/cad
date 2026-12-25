---
id: a-section-strip-thinner-than-epsilon-ends-the-boolean-as-a-defect
kind: issue
title: A knife edge that just breaks a face leaves a section strip thinner than ε, and the Boolean ends as UnpairedLooseEnds, a kernel defect, on legal input
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Found by a designer of `[ev]` PR 10034 (which way a loop turns), 2026-12-23, by running it at the default ε.

A knife edge of 0.02 rad pushed just through a face, through all three operations. The section is a strip along the edge, as wide as the knife is deep in the face:

| The strip | What the Boolean does |
|---|---|
| under ε | ends as `UnpairedLooseEnds`, a defect of the kernel |
| 2ε to 20ε | refuses at `Containment` or `SectorSide` |
| 200ε | builds, and passes the census |

The input is legal, so the first line's ending is false: the author is told that the kernel is broken, where what helps is to push the knife deeper or pull it out. Either the two sides of the strip are one place, which the join glues, or they are too close to tell apart, and the refusal names the two edges.

Where the ends come loose was not traced.

## A second pose (2026-12-25, BOXFINISH)

A ball standing on the cap of a rod whose wall has a notch, the ball flush with a side of the
notch and its radius within 3ε of the rod's. Where the notch ends near the rim, a corner of it
can lie within ε of the ball's own arc, and the union then ends as `UnpairedLooseEnds`: 48 of
420 unions drawn about that corner, two of them looked at, no wrong body among the 420. Until
an edge at that rim was read against the rim, these refused earlier, naming a reading in band.
A sample of the poses is in `a_wall_past_the_rim_beside_what_stands_on_it_makes_no_wrong_body`
(`crates/sweep/tests/a_body_on_a_rods_cap_glues_as_its_rim_reads.rs`).
