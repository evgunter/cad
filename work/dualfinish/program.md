---
id: dualfinish
kind: program
title: DUALFINISH — what a dual (Replay, OverBase) finish leaves once the replay-finish switch lands
status: ready
opened: 2026-12-20
group: kernel/boolean/one-home
prefix: dualfinish/
tag: (DUALFINISH orchestrator)
paths: [crates/topo/src/copy_out.rs, crates/topo/src/finish.rs]
keep_out: [opened 2026-12-20 by splitting BOXFINISH per work/README.md Track size (91 of 30) after the reader door (PR 8457) and read door (PR 8459) landed, every row moved by git mv with its id and body unchanged and a dated note on the row, the switch itself (a-replay-finish-admits-a-body-the-builds-own-finish-refuses) stays on BOXFINISH in flight as PR 9610 and this track's P1 rows are parked on it, PR 9610 also edits rows moved here so its merge of main resolves those moves, territory shared with BOXFINISH - run scripts/work.py territory on your branch and announce the seam in the PR]
---

**No body at a dual is finished.** Ev's decision on PR 8350: each
finish in a dual build copies its body out and gates the base, and the
switch (`a-replay-finish-admits-a-body-the-builds-own-finish-refuses`,
PR 9610, on BOXFINISH) builds it. This track holds what the switch
leaves: the dual's edge door against its base's checks 3 to 6, the
sensitivity request as one gated build with the record deleted, check 7
at a dual, and the dual corpus's, containment's, census's and copy-out's
rows that no comparison reaches yet.

Slate: `work/dualfinish/plan.md`; narrative in `work/dualfinish/log.md`.
