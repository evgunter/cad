---
id: a-limb-3-covers-halving-rows-are-built-for-every-span-before-any-is-halved
kind: issue
title: A marched branch's box chain is built three times over one carrier, 2 to 8 % of a curved boolean
status: open
opened: 2026-12-24
priority: P3
cost: E
refs: [a-carried-ball-sections-narrow-rung-is-walked-as-one-arc-after-its-tube, a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build]
---


Filed by SSIARITH lane `ssiarith/narrow-rung-one-walk`, 2026-12-24, as "limb
3's cover builds every span's halving rows before any link is halved", with
the fix to restrict a span's rows on the first halving of one of its links.

**That premise is false since PR 11224.** `ssi::certify::CoverBase::of` boxes
each span by its own Bézier points, which are those rows, and
`CoverBase::shortened` cuts the narrow rung's links from them. Every span's
rows are read in every build, so nothing is saved by putting them off.

## What is true

`CoverBase::of` runs three times a marched branch, over the same net: for
the tube's proof (`certify_branch`), for the accounting's boxes
(`ssi::branch_tubes`, by `counted_chain`), and for the narrow rung
(`narrow_rung`). A branch that ends at a node, or an open one, builds it
once or twice more in the carry. It was five for a loop before
`ssi/walk-cost` handed the narrow chain on.

Callgrind, `--release`, share of the whole operation at ε 1e-6, 1e-9 and
1.37e-12, the three builds together: ball ∪ rod 3.8, 3.8 and 5.8 %; the
cone bite 7.4, 8.3 and 13.8 %; ball ∪ donut 4.5, 5.4 and 7.9 %. On main of 2027-01-02 (`841e33cdc5`)
with the cures merged they are 2 to 8 %, the operations costing more
elsewhere. Over nine
tenths of a build is the restriction of the four channels to each span.

## Fix

Hold one cover for the branch and read it three times, which saves two
thirds of the shares above. What makes it more than a few lines:

- `certify_branch` builds the first at the caller's scalar and returns
  numbers alone, so the cover has to come out beside them.
- The reader of a held cover must not be handed another branch's: it goes
  with the certificate, as the narrow chain does (`locus_certificate::Narrowed`).
- A certificate lives on an edge, so a cover held in it would live as long.

Open PR 10319 (SECTARMS) edits `SpanRows` and `CoverBase::of`; check it
before building.
