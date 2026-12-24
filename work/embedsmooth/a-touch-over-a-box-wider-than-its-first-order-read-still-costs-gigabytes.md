---
id: a-touch-over-a-box-wider-than-its-first-order-read-still-costs-gigabytes
kind: issue
title: A curved touch whose parameter is too wide for its first-order enclosure is asked of the identity test piece by piece, and reaches gigabytes undecided
status: dispatched
opened: 2026-12-23
priority: P1
cost: M
branch: embedsmooth/wide-touch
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
