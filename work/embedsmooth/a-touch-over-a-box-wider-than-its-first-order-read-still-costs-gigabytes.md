---
id: a-touch-over-a-box-wider-than-its-first-order-read-still-costs-gigabytes
kind: issue
title: A curved touch whose parameter is too wide for its first-order enclosure is asked of the identity test piece by piece, and reaches gigabytes undecided
status: closed
opened: 2026-12-23
priority: P1
cost: M
branch: embedsmooth/wide-touch
closed: 2026-12-24
pr: 10606
---

Found by PR 10178's review, which measured it, and diagnosed in that PR. It is what is left of `a-touch-asked-of-the-symbolic-tier-per-piece-grows-a-fillets-build-past-ten-gigabytes`, for a user whose parameter has a tolerance.

## Measured

A torus on a cone along its contact circle, as a fillet meets a cone, its radius a parameter of ±w. One edge read at `Sym<Interval>`, default ε. "Old" and "first head" are the review's runs at opt-level 1 (`8b08e9b682` is the first head); "now" is PR 10178 with its test crate at opt-level 0, address space capped at 4.8 GB.

| ±w | old | first head | now |
|---|---|---|---|
| 0 | 3.9 s, 650 MB | 0.02 s, 22 MB | 0.13 s, 43 MB |
| 1e-9 | not run | 4.3 s, 657 MB | 0.32 s, 51 MB |
| 1e-8 | 3.6 s, 657 MB | 3.9 s, 656 MB | 0.41 s, 51 MB |
| 1e-6 | not run | 3.9 s, 655 MB | 0.39 s, 51 MB |
| 1e-5 | not run | 3.9 s, 655 MB | 0.39 s, 51 MB |
| 2e-5 | not run | not run | stopped at 100 s, 3.9 GB |
| 1e-4 | out of memory at 4.7 GB | out of memory at 4.3 GB, 20 s | stopped at 100 s, 3.0 GB |

**The fixture is not an exact tangency.** It places the torus by the cone's sine and cosine written as the `f64`s 0.6 and 0.8, whose squares do not sum to one, while the cone's own half-angle is `atan(0.75)`. So the torus misses the cone by a rounding, and the identity test's no is right. Built from the cone's half-angle, as the fillet's mint builds it, the pair is an identity. The table below ("Closed") has both.

## What the ask buys, and what decides

- Up to ±1e-5 the first-order enclosure of the expression reads the touch. It is asked before the identity test, so the dear question is not reached.
- That enclosure's remainder grows as w², about 3.7·w² on this fixture (tube radius 0.1). It passes the default ε, 1e-9, near w = 1.65e-5 (1.47e-9 at 2e-5, 3.69e-8 at 1e-4).
- **That limit is this fixture's.** It moves with the geometry and with ε: about ±1.7e-5 at tube radius 0.01, and ±1.35e-5 at 0.4 (the review's second round).
- Past that, the identity test is asked and answers no at each piece, about 3 s and 90 MB apiece. The normal form's enclosure does not settle it either.
- Halving a piece leaves the remainder where it was (3.690579e-8 before and after): the width is the parameter's and not the piece's. So the cover goes on asking, up to `READS` (512) pieces (`crates/geom-brep/src/contact.rs`), the crossing at both signs as well as the touch.

## Fix

Options, not weighed here:

- stop halving a piece whose halves' enclosures are no narrower than its own, which would leave the edge unread sooner;
- read the expression to second order;
- find why the identity test does not see this identity.

Not taken in PR 10178, because none is plainly free of moving a verdict: a piece the test would have proved must still be read.

Done when the table's last two rows finish within the memory of the others, with the edge read as a touch or refused, and no verdict of a narrower box moved.

## Closed

**The identity test does see the exact touch, at any width.** It was asked of the wrong thing: of the hull bound of each piece, a maximum over eleven coefficients over the root of three norms, each piece with its own angle's sine, cosine and tangent. Asked of the form the bound bounds, it answers at once.

- **The reader asks the form, once.** Where a first cut's bound does not decide on its number or its first-order enclosure, the sine's numerator is asked at a free point: along a line or a conic between two analytic faces one form for the whole edge (`AlongFaces::sine_numerator`), along a row each knot span's own. A row's height over a plane and an end's lower orders are asked the same way.
- **A hull bound asks the tier for no proof** (`Decide::hull_bound_within`).
- **A piece is not halved where the box alone is what is wide** (`unread_throughout`): both its ends straddle the band and no node of its sine has a class.
- **A halving averages.** It took differences, which doubled the coefficients' widths at every level, so a half was wider than its whole.

One edge at `Sym<Interval>`, default ε, everything at opt-level 0, address space capped at 5 GB. "Before" is main after PR 10178, measured on it or on this tree with the old reading switched back on; the row's fixture up to 1e-6 is the table above.

| ±w | exact, before | exact, now | the row's fixture, before | the row's fixture, now |
|---|---|---|---|---|
| 0 | 0.11 s, 42 MB | 0.12 s, 32 MB, touch | not run | 0.08 s, 34 MB, touch |
| 1e-9 | 0.38 s, 50 MB | 0.31 s, 40 MB, touch | 0.32 s, 51 MB | 0.30 s, 41 MB, touch |
| 1e-8 | not run | 0.32 s, 41 MB, touch | 0.41 s, 51 MB | 0.35 s, 41 MB, touch |
| 1e-6 | not run | 0.43 s, 41 MB, touch | 0.39 s, 51 MB | 0.36 s, 41 MB, touch |
| 1e-5 | 0.48 s, 41 MB | 0.30 s, 41 MB, touch | 0.47 s, 41 MB | 0.45 s, 41 MB, touch |
| 2e-5 | 59 s, 1.24 GB, touch | 1.3 s, 90 MB, touch | stopped at 60 s, 2.4 GB | 11 s, 347 MB, undecided |
| 1e-4 | 53 s, 1.24 GB, touch | 1.7 s, 91 MB, touch | stopped at 60 s, 2.2 GB | 2.3 s, 126 MB, undecided |
| 1e-2 | 57 s, 1.25 GB, touch | 1.6 s, 90 MB, touch | not run | 2.2 s, 126 MB, undecided |

The dearest is the inexact fixture just past the width its enclosure reads (1.7e-5 to 3e-5), where halving still narrows a piece and is still tried.

**What it does not reach.** No part built through the public API asks this read over a wide box with a curved carrier yet: `a-revolved-drawn-fillet-refuses-its-tangent-circle-over-any-box`. A touch whose lengths carry more than one decimal literal can pass the tier's coefficient bound and stay undecided: `a-contact-form-with-two-decimal-factors-passes-the-coefficient-bound`.
