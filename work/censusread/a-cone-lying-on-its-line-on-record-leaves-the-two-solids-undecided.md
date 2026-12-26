---
id: a-cone-lying-on-its-line-on-record-leaves-the-two-solids-undecided
kind: issue
title: A cone lying on a slab with its line and both corners on record leaves the two solids undecided, where a rod lying so is sound
status: open
opened: 2026-12-26
priority: P2
cost: M
refs: [a-line-touch-inside-a-wall-is-refused-and-its-record-is-never-asked-for]
---

Found by the review of PR 11319 (`lying_on_a_line` on
`scalar/review-a-crest-beside-a-corner-on-record`). The refusal is in the safe
direction.

## What

A frustum (radii 0.5 and 0.3, 0.8 high) lying on a slab along the seam of its
wall. ε is 1e-9. The census asks for the seam's two corners and then for the
seam. With all three on record no two faces are left, and the two solids are
still `CensusUndecidable`, with nothing more asked for. A rod lying on its seam
is `Ok` with the same three records.

## Not known

What leaves the solids undecided once their faces are read. The start is a
print of that finding's text and of the reading that raises it, against the
rod's.
