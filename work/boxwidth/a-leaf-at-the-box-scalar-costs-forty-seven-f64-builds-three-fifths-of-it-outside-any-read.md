---
id: a-leaf-at-the-box-scalar-costs-forty-seven-f64-builds-three-fifths-of-it-outside-any-read
kind: issue
title: A leaf at the box scalar costs 47 of its own f64 builds on the tour's first drive, and three fifths of that is spent outside any read
status: open
opened: 2026-12-06
priority: P2
cost: H
design: true
---


## Measured

By probe 1's M26, §6 (2026-12-06; `probe/M26-REPORT.md` on
`boxfinish/probe-side-reading` at `e5f59967c9`, probe code on
`boxfinish/probe-switch-off` at `450733e42b`): the tour's first drive,
its 211 certified leaves, each also built at `f64` at its 11 member
points (2,321 builds, timed singly inside the leaf's lane).

- A leaf at the box scalar (`Sym<Interval>`): 371.7 ms mean.
- The same leaf's build at `f64`: 7.9 ms (p10 to p90: 6.9 to 9.3).
- Ratio 47 by sums; 30 to 130 per leaf, median 41.

Of about 383 leaf-seconds on the drive:

| where | seconds | share |
|---|---|---|
| the kernel's own work (the `f64` build) | about 8 | 2 % |
| inside reads (`Sym::decide_sign`): the tier's ladder 117 s, the point reading 20 s, the interval's sign test 0.2 s | about 140 | 37 % |
| outside reads | about 235 | 60 % |

The last line is inferred and not separated: the interval computed at
every operation whether or not anything reads it, together with the
expression node minted at every operation. Not checked: that an `f64`
build shares nothing with an earlier one.

## What is open

What the 235 s is, and whether the box scalar has to pay it. Of 100
reads the plain interval decides 81.5 alone (M26 §5), so the
enclosures are needed where a value is read; what is not known is how
many operations' enclosures are never read by anything, and what the
per-operation node costs beside the arithmetic. The first step is that
split (a counter and a timer on the two, on this drive), before any
design: `design` is set because the answers on offer (an enclosure
computed when first read; a node table that is cheaper to mint;
neither) are different final states.

Beside it: `a-leaf-rebuilds-and-drops-its-early-forms-though-most-read-no-bracket`
(the early memo's per-replay teardown) and the tier's ladder, which is
the read door's ground (`a-margin-definite-at-every-member-of-a-box-…`).

**A caution on the figures above (M28, 2026-12-06).** The prototype's
value side table (`BOXFINISH_M16_VALUES`, a hash insert per minted
operation) alone adds about half again to a leaf on M28's 16-hole
plate (9.3 to 10.4 s without it, 14.3 to 14.7 s with). M26's report
does not say whether its drive had the variable set. The split this
row asks for first must be taken without it, and say so.
