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
It happens at exactly equal radii too, and with tori: the review of PR 11116 drew eleven more,
all flush, with a step of at most 3e-5 past the rim (`wall` 57, 131, 493, 542, 628, 20049,
20502, 20566 and 20574, `short` 20112, `plate` 106, in `probes/review-one-circle/one_circle.rs`
on `review/one-circle`, a82762f9f8).

A ball on a cone can end as another defect there: `ClassificationInvariant`, "single-on-edge
crossing without a flanking record", in five unions of that probe (`cone` 7, 16 in both orders,
21 and 65), each with a wall 1.3e-5 to 2.2e-5 past the rim. Main refused them in other words.
So do `cones` 4, 203, 286, 557 and 769 of its later version (65e7224815), 4 at a slope of 0.3 and 557 at 3,
the others steeper.
`cone` 71 joined them with PR 11225, in the union of the cone's body with the ball's: a zone of
a ball on a cone of slope 0.5, with walls 1.3e-5, 5.4e-5 and 2.2e-5 past the rim. It refused at a
sector's side until the wall's side was read there.
In all of them the wall beside the ball runs on past the rim by a step in band. The cone's line
and the ball's circle part by `s²/2R` at `s` along the line, `R` the ball's radius, which at those
steps is 0.09 to 0.85 of ε: the strip again. Traced no further.
A sample of the poses is in `a_wall_past_the_rim_beside_what_stands_on_it_makes_no_wrong_body`
(`crates/sweep/tests/a_body_on_a_rods_cap_glues_as_its_rim_reads.rs`).
