---
id: an-overconstrained-mate-refusal-names-no-way-out
kind: issue
title: an axis mate beside a plane mate is refused as overconstrained in words that do not say what to do (a coaxial butt joint is one frame mate)
status: closed
opened: 2026-12-18
priority: P1
cost: M
branch: ux/overconstrained
pr: 9796
closed: 2026-12-23
---


## Finding

Found by Ev mating a straight hollow tube to a hollow elbow in the viewer, in chat (2026-12-18). With an axis mate and a plane mate on the tubes' end faces, the edit
was refused: "the constraint is refused at tube1's door: this node's
each of constraints 1, 2 fixes an equation the rest of its bundle
already fixes (the bundle pins its copy). Recourse: delete one of the
named constraints, and write what it held that the rest leave as a
value (an axis mate with a spin is a prismatic joint); where the two
copies also meet, an assertion says so". The two mates agree (both fix
the direction); what Ev wanted, coaxial and butted, is one frame mate,
and nothing said so.

## Fix

Name the freedoms each mate fixes, drawn on the copy (arrows for the
slides and spins each row fixes, the doubly fixed one marked), and when
the clash is an axis mate beside a plane mate on faces square to that
axis, offer the frame mate that says both as one button. The refusal's
words come from editor-core (`EditError::MateRefused`,
`MateFault::Overconstrained`); a change to them is a hand-off there, the
drawing and the offer are this row's.
