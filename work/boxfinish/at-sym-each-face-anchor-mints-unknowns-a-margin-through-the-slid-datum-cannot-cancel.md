---
id: at-sym-each-face-anchor-mints-unknowns-a-margin-through-the-slid-datum-cannot-cancel
kind: issue
title: At Sym<Interval> each face's anchor mints three unknowns per measure, so a margin through the slid datum cannot cancel them
status: open
opened: 2026-12-13
priority: P3
cost: M
refs: [9047]
---

Found by PR 9047's review (`boxfinish/anchor-place`). At `Sym<Interval>`
the slide steps its place back as its own unknown, one per coordinate
wider than a point (`geom_brep::extent::anchor_step`, DL5.2's place row).
So every curved face's measure mints up to three unknowns per call, and
`topo::props::rounding_bound` mints three more where it anchors the
stored surface again
(`the-stated-rounding-bound-reads-the-slid-origin-back-as-a-point`).
A margin whose expression runs through a slid datum cannot cancel those
unknowns: its normal form freezes there, and the decision falls to the
interval channel. Main minted a literal, which cancelled as a constant.

**Measured once, not guarded.** PR 9047 ran `demo-tour certified` on the
branch and on its merge base: identical output apart from timing, with 20
place reads at `Sym<Interval>` and 22,928 at `Interval`. That speaks only
for the tour. A document that measures many curved faces at
`Sym<Interval>`, or decides on a quantity read off a slid datum, can pay
for it in refusals or subdivision, and nothing in the tree counts or
bounds that. A per-run count of anchor unknowns (`k_stats`) beside the
decisions they reach would make it visible.


