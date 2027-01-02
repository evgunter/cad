---
id: one-fillet-verb-draws-every-piece-at-its-own-step
kind: unit
title: fillet(from, r, to) takes both its sides and draws every piece at its own step
status: closed
closed: 2027-01-02
opened: 2026-12-26
priority: P1
cost: H
parent: the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to
branch: repeat/one-fillet
pr: 11378
---

A cut of `the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to`. The spec is `docs/PATHS-DESIGN.md` §2 *Fillet* and
*Closure* (the seam fillet), and §2a item 4.

**It lands under a working name.** Rust has no overloading, so the new verb takes
the name `fillet` only when the old one goes. This unit builds it in
`crates/profile` under the working name `fillet_one`, and
`the-four-fillet-verbs-and-their-arrival-states-retire` stacks on it, renames it and deletes the four old verbs. This unit
lands first, with the written turn of PR 11492 in it; no document,
viewer row or Python call can write the working name meanwhile.

- `from` is `Ahead` or an arc spec, admitted where `arc_to` of that spec
  is. `to` is `Line::along`, `Line::ends_at`, `Arc::Center`,
  `Arc::Radius` or `Arc::Via`, closing as the table in §2 says.
- `along` draws RunIn and Arc, ends at the tangent point, a leg end, and
  never closes (Ev, PR 11422). `ends_at` and the arc arrivals draw RunIn,
  Arc and RunOut.
- The seam fillet is `ends_at(StartArrivesTangent)`. It draws its own
  straight to the entry, and moves no earlier piece, so the first side may
  be an arc. `ends_at(Start(dir))` is a corner at the seam.
- Nothing is owed to a later step: no `Pending`, bound arrival or retrim
  is used by this verb.
- It calls the same fits as the four verbs. Which corner it rounds where
  its sides meet twice is
  `which-crossing-a-fillet-rounds-where-its-sides-meet-twice`.

**Done when**
- each (`from` kind, `to` kind) pair has a drawn test, or is a pair that
  does not type-check;
- against each old verb, on random corners, the new one gives the same
  tangent points and arcs bit for bit, or the PR says why a difference is
  right. This comparison is made once and not kept, since the old verbs go;
- the rounded square of §3 has 9 pieces, and the loop closes on the entry.

Review: **dual**. A stored step's meaning, hard to change later, on
delicate geometry. Difficulty H.
