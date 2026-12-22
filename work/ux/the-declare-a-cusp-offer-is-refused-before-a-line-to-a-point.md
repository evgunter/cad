---
id: the-declare-a-cusp-offer-is-refused-before-a-line-to-a-point
kind: issue
title: a failed profile's 'declare a cusp here' is refused when the next step is a line to a point, so the press does nothing for the fault it answers
status: closed
opened: 2026-12-22
priority: P2
cost: E
closed: 2026-12-22
pr: 9783
---


## Finding

Found sweeping the offers of `crates/viewer/src/recourse.rs` for ones
that do not land when pressed (branch `ux/into-the-world`). A profile
drawn as straight lines through (0, 0), (10, 0), (5, 0), (5, 5) and
back to the start, in mm, fails at step 2: the path turns straight back
on itself. The failure offers "declare a cusp here", and the press is
refused:

> the edit was refused: Profile's sketch refused: the LineTo verb is
> not a legal continuation of tip state DirectedIncoming, at loop 0 step
> 3. Recourse: continue with Line, ArcTo, TangentArcTo, Fillet,
> FilletArc, ArcFillet or ArcFilletArc

The offer is `lever_offer`'s `FailureLever::DeclareCusp` arm, whose edit
`declare_cusp` (`crates/viewer/src/sketch.rs`) writes `.cusp()` before
the step that reverses and keeps that step as it was. After a cusp the
path has a direction, so a step to a point (`ProgramStep::LineTo`) may
not follow.

## Fix

Either write the step after the cusp in a form a directed tip takes (a
line of the same length, where that is what the person drew), or offer
the act only where the edit is admitted, and say the geometry's lever
alone where it is not. Not driven: a reversal whose next step is an arc,
which the refusal lists as a legal continuation.

## Closed

The button is drawn only where the press clears the profile's failure
(`recourse::lever_offer`, through `DocSession::clears`); before a line to
a point the lever is said in words. After a cusp only a leg with no
direction of its own may follow (`line(len)`, a tangent arc, an arc by
its sweep), so a sharp arc is said in words too. Where the reversal is a
`turn`, the cusp is written in the turn's place, which lands
(`offers::a_cusp_is_offered_only_where_declaring_it_clears_the_failure`).
