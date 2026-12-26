---
id: a-values-validity-and-a-selections-arm-are-not-read-through-the-door
kind: issue
title: A selection's arm over a box is taken from the selector's own interval, not read through the door as its sign and validity are
status: closed
priority: P1
cost: M
opened: 2026-12-13
closed: 2026-12-26
branch: readreach/a-selections-arm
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

## Closed (2026-12-26): a selection's arm was the readers' already, but for one case

**Where the arm is read.** Every read of a moving value is the door's
since PR 9980, and the door's walk (`walk` and `node` in
`crates/geom-core/src/sym/read.rs`) takes the arm of a `select`, `min`,
`max`, `abs` and `copysign` from its own reading of the selector. The
number a selection is made with may still be the hull of its arms, and
no reader answers with it. Counted at the door, with the selector's own
interval open: about 0.33 M arms decided over 97 editor-core interval
tests, and 1.38 M over the corpus documents (each variable moved, 45 s a
document, so not every variable), every one with ends. Sweep's boxed
tests have 621 without, where the arm taken has no value itself. An
expression that holds an iterate is E12's exception and is read on its
number.

**What did not conform**: `min` and `max` were ordered by their
operands' ranges and not by the difference, so `max(x, x + ½)` over a
box was read as both arms. The difference decides it now. The arm is
taken so 3,987 times over the same 97 tests, and no verdict, leaf count
or printed table of them moves.

**The makers this row names:**

- `select_le_zero`, `min`, `max`: the number is made as the plain run
  makes it, and stays so. Taking the arm there instead certifies the same
  leaves of the tilted cut (± 0.025 to ± 0.4) and the three-parameter
  plate, and takes a quarter to three fifths longer over five timings (an
  upper bound: the trial walked more than it had to).
- `sym/signed.rs`'s `enclose_form_deep`: read from enclosures of the
  arguments' forms, not from the value's interval.
- `Period::run_from` and the other choices of `Period` leave the value
  world (a count, a branch). Each is asked as a sign, and so reads the
  door in full already. Nothing is added to any record.

**The unsettled asks.** The two counts are M26's, before the door read
ends. Counted again (default ε, before the change above) over the plate
whose hole moves, the gather, the half ball on a rod, the moved pocket and
the tilted cut at ± 0.2 and ± 0.4:

- `period_near_mark`, 95: nearly all are a value within rounding (about
  1e-14) of half a period from its reference, and a few a box that really
  spans it. `near` takes the upper copy, and either copy names the same
  point. 52 hold a selector.
- `curve_pair_span_end_side`, 16: a box whose parameter really passes the
  end of its span (−0.01 to 0.15). None holds a selector.

Reading every open `select` by its normal form as well settles none of
them, nor any sign the tilted cut leaves open over a selector (4 of 94 at
± 0.2, 14 of 2,748 at ± 0.4). The segment boss and the rounded pad left no
sign open in the runs made here, so the table's 2 and 12 are not
explained.

What is left, a selector that is zero at every member, is on
`a-selections-value-over-a-box-is-the-hull-of-its-arms`.
