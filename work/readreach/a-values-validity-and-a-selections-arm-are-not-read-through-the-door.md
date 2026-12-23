---
id: a-values-validity-and-a-selections-arm-are-not-read-through-the-door
kind: issue
title: E12's read door reads a margin's sign; a value's validity and a selection's arm are still read on the value alone
status: dispatched
priority: P1
cost: M
opened: 2026-12-13
branch: readreach/one-view-of-ends
---

ERROR-DESIGN E12 names five reads that go through the read door over a
box: a margin's sign, a value's validity, a selection's arm, a measure's
range and any bracket. PR 8459 builds the first: `Sym::decide_sign`
(`crates/geom-core/src/sym.rs`) asks `read::read`
(`crates/geom-core/src/sym/read.rs`). The others still read the value
alone:

- **Validity**: a value is invalid where its interval is not certified
  (`Interval::is_certified`); `Real::is_poison` and the callers that
  refuse on an uncertified value read that, not whether the expression
  is defined at every member (the door's `Domain::Checked` walk answers
  that question and is asked only inside a sign decision).
- **A selection's arm**: `Real::select_le_zero` at `Sym<Interval>` takes
  its arm from the value's interval; the door's walk reads a `select`'s
  decision over the box for its own enclosure (`walk`'s `select_arms`)
  and nobody else asks it.
- **A measure's range and any bracket**: reported (the drive's ranges,
  `Bounds::lo/hi`), not built; the wider bracket census on
  `nothing-stops-a-new-reader-from-consulting-a-box-values-bracket-outside-the-read-door`.

This row is the first two: each read through the door with its own
row, as the sign is. (BOXFINISH read-door lane, from the fix list)

- 2026-12-20 — moved from BOXFINISH to READREACH by the track split (BOXFINISH log, 2026-12-20).
