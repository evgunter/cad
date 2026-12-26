---
id: a-line-touch-inside-a-wall-is-refused-and-its-record-is-never-asked-for
kind: issue
title: A cylinder lying on a slab along a line inside its wall is refused CensusUndecidable, though the face-face record that would admit it is never asked for
status: open
opened: 2026-12-26
priority: P2
cost: M
refs: [a-two-carrier-curve-touch-has-no-bounded-locus]
---

Found while filing `work/scalar/a-touch-beside-a-corner-on-record-is-refused-with-nothing-left-to-record.md`.
The refusal is in the safe direction.

## What

A half-unit cylinder, 0.25 long, lies on the top of a slab, clear of the
slab's sides. Its wall is two faces that share two seams. ε is 1e-9.

- **The lowest line inside one wall face.** With nothing on record the census
  answers four `CensusUndecidable` (that wall and the top, each flat end and
  the top, the two solids) and asks for no record. With the face-face record of
  that wall and the top, the body is `Ok`. The record of the other wall is stale. The ends
  of the line hold no vertex, so there is none to record.
- **The lowest line on a seam.** The census asks for the seam and its two
  corners, and with those the body is `Ok`.

So the pose can be stated, and only somebody who knows of the record can state
it. The finding says the opposite: "There is no way through yet for a designed
contact". The answers are the same with the skip that PR 11219 removed put back.

## Why

`backstop_face_proximity` (`crates/topo/src/census.rs:15250`) reads the pair's
clearance and raises `CensusUndecidable` where it cannot show one. It does not
ask whether the two faces rest along a closed-form tangent line, which is what
the confirming side reads (`boolean::tangent_pair_at_rest`,
`boolean::rest_line_in_both_faces`).

## Fix

Where that reading would confirm a face-face record of the pair, raise
`UnrecordedContact` for it in place of `CensusUndecidable`. A row for each of
the two poses above: what the census asks for, put on record, is `Ok`. Whether
the line's two ends then need records of their own is
`a-two-carrier-curve-touch-has-no-bounded-locus`.
