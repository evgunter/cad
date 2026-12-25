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
