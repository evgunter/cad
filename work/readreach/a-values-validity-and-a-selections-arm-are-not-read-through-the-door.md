---
id: a-values-validity-and-a-selections-arm-are-not-read-through-the-door
kind: issue
title: A selection's arm over a box is taken from the selector's own interval, not read through the door as its sign and validity are
status: open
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

## 2026-12-23: validity is done, a selection's arm is what is left (`readreach/one-view-of-ends`)

Validity, a measure's range and every bracket read the door
(`Sym::door_ends`). **This row is now the selection's arm alone**, and
takes over that part of
`a-validity-check-an-arm-choice-and-an-off-log-check-stop-at-the-values-non-answer`:

- The makers that take an arm from the value's own interval:
  `select_le_zero`, `min`, `max`, `sym/signed.rs`'s `enclose_form_deep`,
  `Period::run_from`. The value they make over an undecided selector is
  `a-selections-value-over-a-box-is-the-hull-of-its-arms`' question.
- M26 part 1 left 3,188 `period_near_mark` and 3,048
  `curve_pair_span_end_side` asks that the first-order reading does not
  settle: say what each is.

**What an open selector still costs a read** (one drive each, counted at
the door). No pair of ends and no sign was declined because of one.
Ends whose expression holds an open selector, of the ends asked:

| document | ends over one | signs left unsettled over one |
|---|---|---|
| the tour's first drive | 1,232 of 3,416 | 0 |
| plate, 4 holes | 176 of 1,212 | 0 |
| plate, 12 holes, 3 parameters | 5,808 of 26,180 | 0 |
| tilted cut ±0.2 | 968 of 33,074 | 5 of 197 |
| segment boss | not kept | 2 of 16 |
| rounded pad 0.05 | not kept | 12 of 65 |

Whether an unsettled sign over one would settle with the arm read
through the door was not measured.
