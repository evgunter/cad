---
id: a-sphere-face-stating-a-ring-as-its-outer-bound-refuses-as-a-contradiction
kind: issue
title: "import: a sphere face that states a ring as its outer bound, beside a bound round the axis, refuses as a contradiction it is not"
status: open
opened: 2026-12-24
priority: P3
cost: E
---

Found by the review of `importgate/curved-rings` (PR 10265, 2026-12-24).

`entities.rs` (`face`, `crates/step-import/src/entities.rs:1633`) refuses a
curved face whose bounds' winding says which is outer and whose stated
`FACE_OUTER_BOUND` is another: "a curved ADVANCED_FACE whose stated
FACE_OUTER_BOUND is an interior ring, beside a bound that goes round the
surface's axis: the file contradicts itself", and the like for a ring of a
seamless band. On a cylinder or a cone that is true. **On a sphere it is
not**: every loop there has a disc on each side, so no bound of a face is
outer by the geometry, and a file may state any of them so. Which one winds
is a fact of the placement's axis and not of the face, so one face imports
or refuses by the axis the file happens to place its sphere on.

The review's sweep of legal statements at ε 1e-9 met this refusal on 3 of
the statements of a bored ball's wall over turned axes, 9 of a bored cap and
9 of a bored zone. It is a refusal and never a wrong body, and no writer is
known to state a sphere this way, which is why it is P3.

**What would close it:** on a sphere, take the reading of the winding
(`curved_bounds`) whatever the file states outer, since the kernel's chart
needs its rim first and the statement carries nothing against it; keep the
refusal on a cylinder and a cone. A torus wants its own answer first: a
ring on it that bounds a disc has it on one side only, but a rim beside it
parts the surface only with the other rim. The rows are the ringed ball and
cap of `a_ringed_curved_face_reads_back.rs`, with each bound stated outer.
