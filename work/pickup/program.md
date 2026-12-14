---
id: pickup
kind: program
title: PICKUP — single rows taken one at a time from other programs' slates, on the usage left at the end of a week
status: active
opened: 2026-12-14
group: infra/meta
prefix: pickup/
tag: (PICKUP orchestrator)
paths: [work/pickup/*]
keep_out: [each row here was claimed from another program by git mv and keeps its id - its ground is still that program's - run scripts/work.py territory on the branch and note the claim on the source program's log when an orchestrator holds it]
---
**A track with no charter of its own** (Ev, in chat, 2026-12-14): the
usage left at the end of a week, too little to open a program and work
it through, spent on single rows taken from other programs' slates.

Ev's terms: one row at a time, taken through the whole process (spec,
build, review, merge) before the next is picked, so that running out
of usage interrupts at most one row; rows chosen because they need no
designer and no dual review; mostly P0 and P1. A P0 or P1 row claimed
from a program an orchestrator holds is noted on that program's log.
A lower-band row's premises are re-checked before it is taken, and a
row whose premise is unclear gets a note in its body and is left
where it is.

When the sitting ends, a row still here and not finished goes back to
its source program by `git mv`, and this directory is deleted with the
usual ledger note.
