---
id: an-undecided-unlogged-check-sets-a-ray-aside-and-leaves-nothing-on-the-leafs-log
kind: issue
title: An unlogged check that comes back undecided sets a side-reading ray aside and leaves nothing on the leaf's log: the leaf looks decided and its record parts from the witness's
status: open
opened: 2026-11-29
priority: P1
cost: M
design: true
refs: [a-parted-path-with-no-turn-is-reported-as-an-empty-flip-crossing, the-side-readers-ray-rides-the-body-it-reads-over-a-box, a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice, 7700]
---


Found by M19a (the probe lane, 2026-11-29; `probe/M19-REPORT.md` on
`boxfinish/probe-side-reading`; the summary is on `boxfinish/briefs`,
`probe/briefs/fork-parted-path/M19a-summary.md`), on a verb-built
tilted cut driven over a box (a prism less a tool with a slanted wall
that pivots on one toleranced variable). Measured unless marked.

## What happens

- The side reader decides a ray's winding in
  `solid_contain::turned_inside` through
  `geom_core::k_stats::check_unlogged(…, "F23")`. Over a leaf of width
  0.025 that check is undecided. Its `Err` becomes
  `RayFault::InBand(Escalated)`; `side_reader::aimed_ray` maps it to a
  set-aside ray and `side_reader::cast_aims` goes on to the next aim.
- **Nothing of that reaches the leaf's log**: no verdict, no
  escalation. So `classify_replay` sees a leaf with no indeterminate
  decision whose record is another record: it agrees with the
  witness's for 4,291 verdicts of the subtract, then the witness's
  first ray reads (`side_at_infinity_advance`) and the leaf's second
  aim's asks follow (`side_at_infinity_denom`).
- `classify_replay` ends a leaf on any difference (a flip with empty
  evidence today; `Parted`, refused at once, under `[ev]` PR 7700 as
  written). The box is refused, where at a quarter of the width the
  same box certifies whole.

## Why it is not seen on main today

The leaf of width 0.025 bisects first on a logged escalation,
`bool_join_nearest` (undecided over the box, definite at every
member). Anything that decides that one ask exposes the parting: the
form reading under measurement was the first thing that did.

## What is measured about remedies (none is chosen here)

- With a probe switch that bisects a leaf whose record differs with
  no turned decision, every parted 0.025 leaf certifies as two halves;
  the document certifies at every width main does and more; 774 `f64`
  member builds at corners and interior, every certifying vector the
  witness's.
- With the side reader's fixed ray (PR 7848) merged in, the parting
  does not occur on this document at any width.

## The class

An unlogged check whose undecided outcome chooses a path. How many
such sites there are is not counted; the audit ledger's rows that run
a decision off the log (F20, F23, F24, F41, F48 and the rest) are
where to look, each read for what its `Err` does.

A design question: PR 7700's three designers have it as their round 8
(what a leaf is owed here, and whether "refused at once, not bisected"
stands). Nothing is built before they answer and Ev has PR 7700's
updated text. (BOXFINISH orchestrator)
