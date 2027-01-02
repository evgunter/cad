---
id: a-drive-over-a-box-says-nothing-until-it-ends
kind: issue
title: A drive over a box, and a Monte Carlo run, say nothing until they end
status: open
opened: 2027-01-02
priority: P2
cost: M
---

(Found by reading, main `90cf92455ef`, 2027-01-02, when Ev asked on PR 11998 whether a run of many easy
operations would appear to be making progress.)

`docs/DESIGN.md` `[failure]` leaves how long a run may take to its caller, and has a run say how far
it has come after each operation, so that the caller can tell a long run from a stuck one.

- **A range search meets it**: its caller steps it, one replay a step, and can read the answer so far after
  any (`RangeSearch::step`, `answer`).
- **An evaluation tells each step as it settles** (`crates/editor-core/src/eval/crew.rs`).
- **A drive does not** (`drive`, `crates/editor-core/src/drive.rs`). It takes a stop and hands back its verdict at
  the end. By default it may settle up to 65,536 parts, so it can go on for days with nothing to see.
- **Nor does a Monte Carlo run** (`monte_carlo`), which takes as many samples as its caller states.

**Owed:** each says after every replay what is settled. For a drive that is the parts settled, the share
of the box that they fill, and the parts waiting. The share never falls, and it reaches the whole when
the drive ends. But it can stand still while hard parts are halved, so the count of replays is told beside it.
The account is told and never read: the verdict stays the same bit for bit, in either schedule.
A stopped drive hands back none of what it had settled today. Whether it should is part of this.

Inside one operation it is `work/doctail/a-long-operation-reports-no-progress-and-cannot-be-cancelled.md`.

**P2:** nothing is refused or wrong, and the viewer runs no drive.
