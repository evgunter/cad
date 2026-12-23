---
id: a-ring-answered-from-the-gap-leaves-its-escalation-on-the-log
kind: issue
title: A ring answered In from a distance in the band's gap leaves that distance's escalation on the log, and the leaf does not certify
status: open
opened: 2026-12-23
priority: P2
cost: E
---


Found by the second review of PR 10022, on main too. **Measured.**

## What is so

`crates/geom-brep/src/curve_pair.rs` `ring` puts a point in a found meeting's
ring where their distance is within the band's escalation. A distance in the
band's gap is, so it answers `Ring::In`; but the reading was undecided, and
its escalation stays on the node's log. A driven leaf that finds one there
does not certify, though every member has the one answer.

A hinge boxed over `[0, 6e-9]` rad answers `Ok` with two escalations of
`curve_pair_meet_same` on the log. Of 854 boxes that answered, 166 left some
escalation; how many are this one was not counted.

## Owed

`In` says only that the point is within the escalation at every member, and
such a distance decides that. So the reading is recorded as that answer and
not as an open question. An open ring that a later reading passes is
superseded already.

## A part that stays at its cut does the same

`walk.rs` `leaves` answers `Ok(false)` where every piece of a part lies short
of the band's far edge. Over a box of a small loop's size (`1e-10` to `3e-9`,
the node's cubic of `one_spline_rows.rs`) every member has that one answer, and
the pieces' own attempts stay on the log as many `curve_pair_walk_foot_clear`
and `curve_pair_walk_foot_piece` escalations (measured by the review of PR
10117). The cure is the same one: what the answer was read past is no open
question of it.

A bow tie whose middle slides from 0 to `28 ε` past its cut has its crossing at
every member, and `f64` answers at each of the six members tried. `Interval`
and `Sym<Interval>` refuse. No body is known to reach it.

**Closes when** the hinge leaves no `curve_pair_meet_same` escalation, and the
small loop's box no `curve_pair_walk_foot_clear` or
`curve_pair_walk_foot_piece` one.
