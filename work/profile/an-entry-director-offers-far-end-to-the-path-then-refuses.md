---
id: an-entry-director-offers-far-end-to-the-path-then-refuses
kind: issue
title: TipState::Angle is one state for an entry director and a fillet's arrival director, so after an entry Toward the lattice offers FarEndTo, which the path then refuses FarEndAnchorWithoutFillet
status: closed
opened: 2026-11-06
closed: 2026-12-26
priority: P3
cost: M
---


**Found by PR 6549's style review (ROUND, 2026-11-06); carried out of
`a-corner-behind-the-incoming-rays-start-names-no-recourse`, whose unit did
not take it.**

`TipState::Angle` (`crates/profile/src/path/program.rs`) is reached two
ways: by a director at `Entry`, and by a director on a fillet's arrival
side. Its lattice row admits `FarEndTo` (right for the second), so after
`at(p).toward(d)` the lattice refusal's recourse (PR 6549, derived from
the table) offers "At or FarEndTo", and `FarEndTo` there is refused by the
path door as `FarEndAnchorWithoutFillet` (`crates/profile/src/path.rs`).
The recourse is lattice-true and not acceptance-true. Either the two
reachings become two states (so the table says what the path accepts),
or the path's refusal moves into the lattice; which is the unit's to
decide.

Moved from ROUND to PROFILE on 2026-11-20, by `git mv`, when ROUND merged into PROFILE: ROUND held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one PROFILE carries.

## Closed

No director is written at the entry any more: a chain starts with
`start(p)`, so `TipState::Angle` is only a fillet's arrival, and
`FarEndTo` there is always taken. `FarEndAnchorWithoutFillet` is deleted
(`work/repeat/the-entry-is-one-value-start-p.md`).
