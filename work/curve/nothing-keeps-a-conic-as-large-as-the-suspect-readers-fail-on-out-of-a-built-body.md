---
id: nothing-keeps-a-conic-as-large-as-the-suspect-readers-fail-on-out-of-a-built-body
kind: issue
title: Nothing keeps a conic as large as those the suspect readers fail on out of a built body
status: open
opened: 2027-01-02
priority: P1
cost: M
refs: [7523, 11604]
---


Found by the review of PR 11604.

`work/curve/plan.md` ("One constraint on every conic unit") orders the
conversion of the remaining conic readers before the edge certificate's size
limit is lifted for a conic held on its arc, so that the readers a sweep marks
suspect do not become reachable in a built body. It took that limit, 1.7e6 m of
semi-axis at ε 1e-9, to be what keeps them out. **It is not.** Measured at ε
1e-9 (2026-12-26):

| what | semi-axis |
|---|---|
| the certificate accepts a plane's own cut of a cylinder, and two equal cylinders' ellipse | to 4e8 m |
| the largest section in a built body on main (a split rod) | 4.0e6 m |
| the same with PR 11604 (a filleted roof's end cut; 1e7 m refuses) | 7.1e6 m |
| the suspect readers known to answer wrongly | from 1e8 m |

So between the largest body seen and the first wrong reader there is more than a
decade, and no check that holds it. No wrong answer was found in a built body.

**First step**: find the largest conic that any door puts in a built body, on
main, at ε 1e-6, 1e-9 and the least ε: splits, Booleans, blends, sweeps, the
import. Then either a guard at the door where a body comes to exist, or a proof
that the refusals each door already has suffice.

Ev agreed to PR 7523 on a premise that is now measured false, so if the findings
call for a different rule, that goes to Ev as an `[ev]` PR with the
measurements.
