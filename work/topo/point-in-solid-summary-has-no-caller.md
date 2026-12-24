---
id: point-in-solid-summary-has-no-caller
kind: issue
title: PointInSolidError::summary has no caller, and its doc says the census reads it
status: closed
priority: P4
cost: E
refs: [tier-three-renders-every-carried-curved-containment-refusal-as-not-yet]
opened: 2026-10-06
closed: 2026-12-24
---

## What

`solid_contain.rs` `PointInSolidError::summary` is `pub` and
its doc says it is "the one vocabulary a consumer that carries a
`&'static str` reads (the census's containment arm names the witness
it could not decide with it)". Nothing calls it: a grep for
`summary()` over `crates`, `demos`, `tools` and `benches` finds no
call. The census's containment arm reads a refusal through
`census.rs` `Undecided::of_point_in_solid` instead, which places each
arm by name.

It is also a second, unmaintained rendering of the same refusals: its
`Self::Loop(_)` arm says "the in-plane region walk ... refused" for a
corrupt loop and an in-band walk alike, and its wording ("ε",
"schedule ray", "material witness") is the kernel's, not a user's.

## Direction

Delete it, with its doc's claim; or, if a consumer wants it, give it
that caller and match `Loop` by arm the way `of_point_in_solid` does.

## Re-homed at TOPO's cut (2026-10-11)

Moved from TOPO to TOPOTAIL when TOPO dropped to P2 and split on its priority seam (`work/topotail/log.md`). TOPO kept the Euler surgery doors; this row is a torn-record, refusal-recourse or code-hygiene row, or a parked boolean or placement row.

- 2026-11-02 — moved from TOPOTAIL to TOPO by `git mv` when TOPOTAIL merged into TOPO, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and TOPOTAIL had fallen far under it).

## Closed (2026-12-24, tracker clean-up): fixed

`boolean`'s side reading calls it: `crates/topo/src/side_reader.rs` renders `PointInSolidError::summary` in two arms.
