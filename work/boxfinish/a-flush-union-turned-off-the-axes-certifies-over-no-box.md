---
id: a-flush-union-turned-off-the-axes-certifies-over-no-box
kind: issue
title: A flush union whose blocks are both turned off the axes certifies over no box on a corner's slide, where the same union along the axes certifies in one leaf
status: closed
opened: 2026-12-24
closed: 2026-12-25
priority: P1
cost: M
pr: 11101
---

The pair of `a-flush-unions-record-parts-where-an-edges-end-moves-along-its-own-line`,
both profiles turned about the origin and the corner still sliding along its own
edge, its dimension written into both coordinates. `Sym<Interval>`, ε 1e-9, one
leaf over the whole box. Every one of the five cases, `(0, 1)` among them:

| turned by | ±1e-3 m | ±1e-5 m |
|---|---|---|
| 0.3 rad | the union is refused | 17 to 20 readings open for a corner, 50 for the far side |
| 1.1 rad | the union is refused | the union is refused |

At 0.3 rad and ±1e-5 the first reading open is `SpanRead::EndChord`, at entry
3,572 to 3,852 of 13,221. So the leaf is lost long before the router's
questions, whose cure took 20 open readings to 17.

The refusals looked at are `CrossingInsertion` for the corners and a
`Containment` that escalates for the far side at 0.3 rad and 1e-3. None is
traced, so whose reader it is is not known: `SpanRead` is `geom_brep`'s
`curve_pair::span`, and the insertion is the boolean's `reduce`.

At 1.1 rad the `f64` record at the nominal also parts from other members' for
the four corners, at `PlaneEqRead::Parallel`: Zero at the nominal and Positive at
a member 1e-3 away. By its look that is
`faces-parallel-at-the-nominal-alone-leave-every-leaf-that-holds-it-open`, the
leaning wall beside a side of the other block, and it is not traced here.

Measured on main `8bc90969efe` with a scratch build of the router's cure, and
without it.

**Touches a hair off zero.** Turned coordinates leave a touch a rounding away
from zero, so its expression is not the zero form. Of 1,500 symbolic pairs of
edges the review of PR 10873 found 15 open at the router with that PR and
closed before it, and 13 the other way. Whoever cures turned blocks meets it.

**Done** when a turned pair certifies over a corner's slide at a width that a
dimension's tolerance has, and a row holds it.

## Closed (2026-12-25): the title is wrong

**The coordinates above were typed in already rounded.** A turned pair
certifies in one leaf at ±1e-3 where the document writes the turn: as
arithmetic, or by an angle. The corners are then on one line as expressions.
Measured on main `99853dd0702`, ε 1e-9, one leaf at ±1e-3 but where it says
leaves:

| the turn | corners | the far side |
|---|---|---|
| an angle, 0.1, 0.2, 0.3 or 1.3 rad | all four | certifies |
| an angle, 0.45 rad | `(2, 0)` and `(2, 1)` | certifies |
| an angle, 0.7, 0.9 or 1.1 rad | none | certifies |
| 0.3 rad, its sine and cosine typed | all four | not at ±1e-3; 2 leaves at ±1e-5 |
| 0.6 and 0.8 typed | none | not at ±1e-3 |
| 0.5 and 0.5, or 0.625 and 0.75, typed | none | certifies |
| 0.3 rad, the coordinates typed (this row's case) | 2 leaves at ±1e-5 | the same |

`a_turned_flush_union_certifies_over_the_same_moves` holds the 0.3 rad pair, all
five moves. Three causes are left, each with its row:

- **`PlaneEqRead::Parallel`, on the nominal alone**, for every corner in the
  table that does not certify in one leaf but the last line's:
  `faces-parallel-at-the-nominal-alone-leave-every-leaf-that-holds-it-open`.
- **The symbolic tier's 256-bit cap**, for the far side under a typed sine and
  cosine: `the-default-ladder-has-no-wider-ring-to-try`, in `work/sym`.
- **Rounded coordinates**, the last line:
  `a-corner-typed-in-rounded-coordinates-reads-off-its-line-by-the-square-of-the-box`.
