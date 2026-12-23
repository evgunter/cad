---
id: readreach
kind: program
title: READREACH — the read door's reach: values, validity and a selection's arm read past the read door, bracket reads outside the decision door, and what was built for wide reads
status: active
opened: 2026-12-20
group: kernel/boolean/one-home
prefix: readreach/
tag: (READREACH orchestrator)
paths: [crates/geom-core/src/sym/read.rs, crates/geom-core/src/sym.rs, crates/geom-core/src/real.rs]
keep_out: [opened 2026-12-20 by splitting BOXFINISH per work/README.md Track size (91 of 30) after the reader door (PR 8457) and read door (PR 8459) landed, every row moved by git mv with its id and body unchanged and a dated note on the row, the bracket reads of tier 3's certified lanes (tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it and the rows cut from it or decided with it) stay on BOXFINISH while PR 9104 edits that row and are this track's to claim once it lands, territory shared with BOXFINISH - run scripts/work.py territory on your branch and announce the seam in the PR]
---

**A box value is read through its expression at one door.** ERROR-DESIGN
E12 (Ev, PR 7852) names the reads that enclose the expression over a
box: a margin's sign, a value's validity, a selection's arm, a
measure's range and any bracket. The read door (PR 8459,
`crates/geom-core/src/sym/read.rs`) builds the first. This track
holds the rest: validity and a selection's arm read through the door,
bracket reads that decide outside the decision door, and the sites and
compensators that were built because a value read wide over a box,
re-judged now that a read encloses the expression. Its tail is the
reach census's (`probe/reach-census.md` on `boxfinish/reach-census`).

Slate: `work/readreach/plan.md`; narrative in `work/readreach/log.md`.
