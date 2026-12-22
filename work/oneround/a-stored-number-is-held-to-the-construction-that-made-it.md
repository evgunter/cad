---
id: a-stored-number-is-held-to-the-construction-that-made-it
kind: issue
title: What holds a stored number to the construction that made it: the two-chain argument behind the admission floor's room
status: open
opened: 2026-12-18
priority: P3
cost: M
parent: site-rounding-charges-owed-a-re-posing
refs: [9580]
design: true
---


PR 9580 (approved by Ev 2026-12-18) moved this argument to a row of its own. It is the third alternative in that PR's body, and the fork's rounds are on `analysis/design-fork/what-the-admission-floor-covers`.

The argument: an equality in real numbers stands two chains away from its reading, the construction that stored a number and the reading of it. So the rounding a reading must fit is up to two posed chains, which is one reason why 32 unit roundoffs of the diagonal leaves room over a single reading's measured 12. Both designers found it true as far as measured. The admission text does not rest on it, for three reasons:
- it adds a per-chain constant nothing reads;
- it needs each reading to state its own rounding count, an estimate PR 9022's sentence says no site holds;
- it promises that the kernel never calls its own construction off, which nothing checks.

The open question: what, if anything, should hold a stored number to the construction that made it? Options include a check at the construction's door, a row on stored data, or nothing, with the floor's room as the only margin. Raise it again if a reading is found that needs both chains' rounding to decide right.
