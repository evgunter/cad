---
id: an-exact-wall-over-two-wide-arcs-takes-a-minute-at-a-symbol
kind: issue
title: A lofted wall over two wide arcs takes a minute at a symbol, because its rims' residuals outgrow the symbolic tier before they cancel
status: open
opened: 2026-12-25
priority: P2
cost: M
---

On `lathe/loft-exact-wall` (`8c4a8d0977`), where a lofted arc is one wall, with
the wall's stretch held as one number, as PR 11061 has it on main. `loft_body`
at `Sym<f64>` takes 60 s: a square whose right side is an arc, bulge 3.0 below
as the symbol, 2.9 above, 4096 terms, degree 128, release. At `f64` it takes
0.4 s. Main, with three walls an arc, takes 2.4 s.

## Where it goes

| | seconds | verdicts | proved |
|---|---|---|---|
| the arc rims' hull, check 4 | 38 | 2 | 0 |
| the arc rims' sampled residuals, check 3 | 15 | 18 | 1 |
| two `IsoImageRead` decisions | 3.8 | 2 | 0 |
| the edges' mapped samples | 1.3 | 6 | 0 |

The table holds verdicts of 3 ms and more; check 3 has two quick ones besides,
both proved. A verdict that is not proved is walked three times (plain, early, door). In the
71 verdicts that the tier refused over the build, 1,059 nodes froze on its
256-bit coefficient bound and 134 on its 4,096 terms. An operation of a frozen
node cancels nothing, so the zero is not seen. No answer is wrong: each is then
read on its number.

## What did not help

- **Joints at dyadic parameters**, four equal pieces for three: over 300 s, and
  still 3 of the 20 check 3 rows proved, as before. At bulges 2.0 and 1.0, four
  pieces and two, more is proved and the build passes 300 s from 17. So the
  thirds that `f64` rounds are not the cause here.
- **The hull asked of numerators**, with no quotient by the wall's weight: 60 s,
  and 57 with the sum of components for the norm.

Joints at 3/8 and 5/8 with three pieces were not tested: the experiment did not
reach every reader that takes joints as uniform, and the body did not finish.

**A drive over this body does not run today.** With a bracket on the bulge, of
no width included, the section is refused before a wall is built, since an
arc's weight must be one number. That was read on main's code.

## What it asks

Smaller forms for a rim's residual, or a cheap way to learn that the tier will
not prove one:
`work/sym/a-margin-that-is-no-identity-climbs-every-rung-before-it-says-so.md`.
