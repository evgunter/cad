---
id: a-crossing-at-a-third-of-a-milliradian-leaves-a-stopped-pieces-window-undecided
kind: issue
title: A curve-pair walk stops a piece at a shallow crossing while its window still proves no basin
status: open
opened: 2026-12-24
priority: P3
cost: E
---

Found by the review of PR 10798 (its probe's case `31 1930`, class
near-tangent; probes on branch `shell/review-10798-a`).

Two quartic splines in one plane cross twice, 2.4 mm apart, at angles whose
sines are `3.6e-4` and `3.5e-4`, and a third time at `0.015`. `meet`
refuses `Escalated` on `MeetRead::Window`, in either order, and finds the
three meetings. Main `8bc90969ef` answers all three.

**The cause.** `curve_pair/walk.rs`'s `stops` halts a piece at the tangency
floor, here `2.4e-6` m from a summed curvature of 26 per metre. A window
proves its basin where the sine passes twice the turn over the run from the
piece to its polished pair. Between the two crossings a pair polishes to one
of them from several micrometres off, or stays between them, and there the
turn is as great as the sine. Main read the curvature over the whole carrier,
so its floor was smaller and its windows were narrower.

**What would mend it.** Halve a stopped piece on where its window proves
nothing and its pair is no touch. At a true touch no window proves its basin,
so the rule has to tell the two apart first, or it spends the budget on every
touch.
