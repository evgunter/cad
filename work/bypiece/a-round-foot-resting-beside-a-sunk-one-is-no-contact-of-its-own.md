---
id: a-round-foot-resting-beside-a-sunk-one-is-no-contact-of-its-own
kind: issue
title: A flat face with a round rim that rests on another piece is not read as a rest, so it is no contact of its own, and an overlap elsewhere between the two pieces stays loud under its Gap
status: open
opened: 2026-12-25
priority: P2
cost: H
---

## Finding

The census records a touch of two overlapping pieces where it reads their
materials apart beside it (`record_at_rest`, `crates/topo/src/census.rs`).
It does not read two flat faces on one plane where an edge bounding one of
them is curved: the pair is `CensusUndecidable`. Nor does it read a corner
in such a face. So a round foot, or a pin's head round its shank, gains
nothing from that rule: its rest is not recorded, rides the overlap's
evidence, and keeps the overlap loud under a `Gap` that would quiet it.

Read through the document, at f64:

- A pin of radius 0.505 through a bore of radius 0.5 in a plate, its head
  (round, radius 0.8, or a square of half-width 0.8) flat on the plate's
  top. Loud, with no assertion that quiets it. Of the square head, its four
  edges in the plate's top are contacts of their own; its corners and the
  face are not.
- A table with one foot sunk 0.1 into a plate and a round foot, radius 0.2,
  resting on it: the same. With a square foot the rest is one contact, and
  the overlap is quietable.

`a_headed_press_fit_is_not_quietable`
(`crates/editor-core/tests/intent_s5_c_quietable.rs`) pins the first. Where
nothing overlaps, the same faces are undecided too, and the pair is a
could-not-look finding.

`work/atrest/the-census-cannot-record-a-curved-seat-between-two-solids.md` is
the curved seat itself, a shaft in a bore. Here both faces are planes, and
only their rims are curved.

## Owed

The census reads two flat faces with curved rims, opposed on one plane, as it
reads two with straight ones, and a corner in one.

**2026-12-28 (GREEN, lane C, round 13).** The headed press fit of the first
bullet is quietable on main since SCALAR PR 11219 ("A round seat needs its
pair of faces alone"; bisected, its first parent `6f56cef9e00` still `[false]`),
and its row is re-blessed as `a_headed_press_fit_is_quietable`. The square head,
the table's round foot and the could-not-look finding where nothing overlaps
were not read.
