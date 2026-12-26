---
id: a-long-line-after-a-short-leg-refuses-both-as-a-corner-and-as-a-continuation
kind: issue
title: A long line at a slight angle to a short leg refuses both bare and as a declared continuation, and each refusal offers the other
status: open
opened: 2026-12-24
priority: P3
---

Found while `ellipse_to`'s departure check was fixed for the same fault
(PR 10480, M1), and measured at ε 1e-9 on 2026-12-24. The two checks are
main's own. The second column was measured as `continue_to(q)`, which
`.tangent().line_to(q)` has replaced on the same kernel; the recourse
texts are the ones of that day.

A leg of 0.01 along +x, then a line of 1 that ends `t` off its ray:

| `t` | `line_to(q)` | `continue_to(q)`, now `.tangent().line_to(q)` |
|---|---|---|
| 0.5ε | `JunctionTurnWithinTolerance` | draws |
| 11ε | `JunctionTurnWithinTolerance`, whose recourse names `.continue_to(p)` | `ContinuationTargetOffRay`, whose recourse names `line_to` |
| 20ε | the same | the same |
| 300ε | escalates | `ContinuationTargetOffRay` |
| 1100ε | draws | `ContinuationTargetOffRay` |

So from ε to 1000ε off, neither draws and each sends its author to the
other. `line_to` reads the turn over the shorter leg's arm
(`junction_check`, `crates/profile/src/path.rs`), and, after `.tangent()`,
`line_to` reads
how far `q` is off the ray, which is the same turn over the longer leg
(`Incoming::lands_on_ray`, the same file).

The declared reading is by position on purpose (PATHS section 2,
"Legs": `line_to(q)` checks that `q` lies on the bound ray, by its distance
from it), so that a run of lines cannot drift. So the remedy is not
simply the lesser arm, and it may be the texts alone: at such a turn the
way out is to move `q` onto the ray, or to lengthen the short leg.
The junction's text (`JUNCTION_TURN_LEVER`) no longer sends its author to
the target check: it offers `.tangent().line(len)`, which always draws.
`ContinuationTargetOffRay`'s is as it was.

## 2026-12-26: two repairs that were tried on paper

From REPEAT's fork on a joint's arm (`[ev]` PR 11353), which leaves this
case out on purpose. Read and reasoned, not built.

- **The joint's own reading for `.tangent().line_to(q)`** promises more
  than the numbers hold. A straight leg after `.tangent()` on a straight
  piece continues it by construction (`ChainShape::continues`), so the
  document expects one wall for the two, and the distance check is what
  makes that true. After an *arc* the leg continues nothing, and there it
  does take the joint's reading, by that PR.
- **The distance from the run's line, times `min(run, leg)/leg`** closes
  the table above and breaks elsewhere. After 1 m and then 0.01 m, a leg
  of 1 m that ends 50ε off refuses it, and refuses bare too. So do equal
  legs that each turn 0.9ε from the last.

What both failures share is that the bare spelling reads one *piece* and
the declared one the whole *run*. A joint read between two whole straight
runs would ask both one question. Its open points:

- a run grows after its first joint is read, so that joint has to be read
  again;
- which pieces form a run is not unique inside the band;
- the row that PR 5498 pinned (forty points on one slightly tilted line)
  would change its answer.
