---
id: a-short-arc-in-the-others-zero-refuses-on-its-own-two-ends
kind: issue
title: A short arc that lies in the zero of another curve refuses on its own two ends: a run joins an end to what is inside a span, and never to the span's other end
status: open
opened: 2026-12-24
priority: P2
cost: E
---

Found by the fix of
`two-meetings-the-ends-find-at-one-root-are-taken-for-both-roots`. **Measured**
on that fix, at `f64`: a needless refusal, and never a wrong answer. The code at
fault is as on main.

## What is so

An arc `3 µm` long, of radius 0.3, is touched at one end from inside by a circle
of radius 0.1, and is nowhere more than `0.04 ε` from it. That is one meeting.
Both the arc's ends are found, and `meet` refuses on `curve_pair_meet_stretch`:
the point between the two is on the circle, and the two are `3 µm` apart.

`crates/geom-brep/src/curve_pair.rs` `run_from` joins an end's meeting to the
meetings *inside* its span, and passes over the one at the span's other end. So
nothing makes the two one, though the run between them is certified.

## Where it reaches a user

A boss of radius 0.3 on a plate with a hole of radius 0.1 that touches its rim
from inside, one rim cut `3 µm` either side of the touch. The union refuses at
that meeting in one order of the solids. In the other it refuses later, at the
result's tied vertices, so curing this builds neither.
`a_closed_conic_in_the_partners_face::short_arcs_at_a_crescents_tip`, "the
boss's only" and "the hole's only".

## Owed

A run certified from one end of a span to the other joins the two, where the
other span goes along it too (`run_joins`).

**Closes when** such an arc reads one meeting, in either order, and the two
poses above refuse alike in both orders.
