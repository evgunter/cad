---
id: a-selections-value-over-a-box-is-the-hull-of-its-arms
kind: issue
title: A selection's value over a box is the hull of its arms wherever the value's selector straddles, though its expression may decide the arm
status: parked
opened: 2026-12-06
priority: P2
cost: H
blocked_on: [a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice]
design: true
---


Found by the reach census (PR 7852). The reach census (`probe/reach-census.md` on `boxfinish/reach-census` at `365a6b5bc8`, 2026-12-06; read or swept, nothing built) holds the site lists with file and line (B-geom).

At `Sym`, the value of `min`, `max`, `abs`, `copysign`, `floor`,
`select_le_zero`, `atan2` and a hull is `T`'s hull of the arms
wherever the value channel's selector straddles; the expression is
consulted only by a later zero proof. About 1,060 `min`/`max`/`abs`
lines are not enumerated. Site rows that are special cases:
`a-select-arm-read-over-the-whole-box-leaves-its-domain-in-half-exp-and-a-ruled-regions-aim`,
`three-values-read-wide-over-a-box-make-half-the-tour-drives-undecided-asks`,
`a-margin-through-a-hull-…`, `an-axis-pairs-bound-reads-the-chord-…`,
`the-fillet-reads-two-signs-…`.

ERROR-DESIGN E12 (Ev, PR 7852) names the choice of a selection's arm
among the reads that enclose the expression. **What needs deciding**
is the mechanism: the selection's own value stays a hull with the
arm read where it is consulted, or the hull is minted as an atom that
carries its children (the read door's row names that as its first
step for a decision's margin). Weighed with the read door's shape in
hand.

Signed: (BOXFINISH orchestrator)
