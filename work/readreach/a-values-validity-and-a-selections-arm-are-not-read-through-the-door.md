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

## Closed (2026-12-26, PR 11645)

**The arm is read where the value is.** The number a selection is made
with may be the hull of its arms, and stays so. The door's walk (`walk` and
`node`, `crates/geom-core/src/sym/read.rs`) takes the arm, and every read of
a moving value's ends, validity and sign is met with it. Two places did
not conform and now do:

- `min` and `max` were ordered by their operands' ranges and not by the
  difference, so `max(x, x + ½)` was read as both arms.
- `Real::left_out` made its opaque remainder from the bound's own number,
  which no later read could narrow. It takes the bound's ends.

**What still reads the number itself**, from a search for its readers
(`own_number`, `Sym::value`, `point_value`, the hull, the `LaneBox` impls):

- a value whose expression holds an iterate, E12's own exception, and a
  margin from `Decide::free_identity`, whose number bounds another real
  than its expression (E12 states both);
- `SpanLocate::point_value`, `plain_constant` and `Real::same_number`,
  which name the number the build computed with, and answer at a point;
- a number made from other numbers (each operation's, a hull's, a meet's),
  whose own reads are the door's again;
- `SolveScalar::upper`
  (`work/msolve/a-mate-on-an-axis-reads-an-upper-end-as-a-sign-past-the-read-door.md`),
  and beside it `quoted`, a proposal that is checked, and `exactly_zero`,
  which answers only at `[0, 0]`;
- an arm whose selector is a meet of two readings, which is taken from the
  expression alone
  (`an-arm-chosen-by-a-met-value-is-taken-from-its-expression-alone`).

**The makers named above** need no change. `Period`'s choices are asked as
signs, and `enclose_form_deep` reads its arguments' forms.

**The unsettled asks**, recounted (default ε; a plate whose hole moves, the
gather, a half ball on a rod, the moved pocket, the tilted cut at ± 0.2 and
± 0.4):

- `period_near_mark`, 95: nearly all are a value within rounding (about
  1e-14) of half a period from its reference, and a few a box that spans
  it. `near` takes the upper copy, and either copy names the same point.
- `curve_pair_span_end_side`, 16: a box whose parameter really passes the
  end of its span.

A `select` read harder, by its normal form, settles none of them. The
table's 2 (segment boss) and 12 (rounded pad) are not explained: neither
left a sign open in these runs. A selector that is zero at every member is
on `a-selections-value-over-a-box-is-the-hull-of-its-arms`.
