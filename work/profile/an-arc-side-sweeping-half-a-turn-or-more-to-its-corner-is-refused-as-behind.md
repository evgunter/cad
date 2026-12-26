---
id: an-arc-side-sweeping-half-a-turn-or-more-to-its-corner-is-refused-as-behind
kind: issue
title: an arc side that sweeps half a turn or more to its corner is refused BehindIncomingRay, a cap no clause states
status: open
opened: 2026-10-13
priority: P2
cost: M
refs: [the-period-jump-has-no-ruling]
---


Found by the PCERT design fork on `the-period-jump-has-no-ruling`
(both designers, executed; 2026-10-13).

## What happens

`profile::path::arc_fillet`'s `advance_gate` and `reach_gate` read an
arc side's sweep to its corner through `profile::sugar::signed_swept`,
which folds into `[−π, π)`. A corner more than half a turn along the
arc reads negative, "behind", although a circle has no behind: only a
ray does. Repro:

```
Open.arc_fillet(Center { c: (0,0), winding: Cw, p: (0,2) }, 0.2)
    .toward(1, -1)
    .to((x, -3))
```

`x = 1.0` (the corner at half a turn), `0.9` and `0.5` (past half a
turn) give `NoCornerOfPair`, both corners `BehindIncomingRay`; `x = 1.1`
and `1.5` (under half a turn) build. No PATHS-DESIGN clause caps an arc
side's sweep. The fillet setback reads the same way: a tangent point more
than π along a leg longer than π reads as behind.

## What closes it

The gates read the forward sweep in `[0, τ)` on a circular side and
refuse only a zero sweep (the corner on the anchor), as a ray refuses a
corner at its start; the S8 ladder chooses between two admitted
corners. The setback folds about the leg's middle (`m + centred(d − m)`,
`m = extent/2`), its branch a `whole_period_count` literal at the leg's
radius. Ev ruled this the answer (PR 4975, 2026-10-14): no half-turn cap;
on a circular side "behind" does not exist, and the only corner the
gates refuse is one on the anchor.

## Re-homed at PATHS's close (2026-10-21)

Moved from `work/paths/` to PROFILEREST (`work/profilerest/`) when PATHS closed. PATHS's live rows went to four programs opened at this close and cut along the priority seam (PROFILE, PROFILEREST, PROFILETAIL, PROFILEPROSE; `docs/doc-ledger/paths-leaves-the-tracker.md`). The item's id, content and history are unchanged.

Moved from PROFILEREST to PROFILE on 2026-11-20, by `git mv`, when PROFILEREST merged into PROFILE: PROFILEREST held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one PROFILE carries.

## A side with a written point ahead of its tip (2026-12-25)

A fused side whose mode writes a point (`End`, `Sweep`, `ArcLen`, `Bulge`,
`Via`, `Center`) is anchored at that point, a leg on from the tip its run
leaves. So it has a second condition: the trimmed run passes the point and
ends before the tip comes round again. The corner does not decide that. A
corner just past the tip, trimmed back past it, leaves a run that holds
the point, and one the same distance past the tip with a shorter setback
does not.

`path::arc_fillet::resolve` decides it on the fillet that the ladder
picks, where the setback is known (`IncomingSide::run_short_of_full`,
`Gate::PathFilletRunFull`), and refuses with
`CornerReason::PointOffTrimmedRun`. The advance gate has no part in it, so
the ruled repair stands as worded: the gate refuses only a corner on the
anchor. `run_short_of_full` reads how far the corner is past the point
through `signed_swept`, as the gate does, so the two readings change
together.
