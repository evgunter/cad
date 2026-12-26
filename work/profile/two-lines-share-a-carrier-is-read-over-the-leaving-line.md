---
id: two-lines-share-a-carrier-is-read-over-the-leaving-line
kind: issue
title: Whether two lines at a joint share a carrier is read over the leaving line, so a joint beside a short line reads differently each way round
status: open
opened: 2026-12-26
priority: P2
cost: M
refs: [a-long-line-after-a-short-leg-refuses-both-as-a-corner-and-as-a-continuation]
---

Found by both designers of REPEAT's fork on a joint's arm
(`[ev]` PR 11353), each by a probe. It needs no ruling: the README
already asks for the other behaviour.

`seg::joint_tangency` (`crates/profile/src/seg.rs`) asks two lines for a
shared carrier before it asks their turn, as the distance of the *leaving*
line's far end from the arriving line's carrier (`chord_side_reported`,
`Gate::ChordSide`). That is `sin φ` times the leaving line's length, where
the turn itself is read over the shorter of the two. So one stored joint
gets two answers. A line of 0.01 m, then one of 1 m whose end stands 5ε
off the first one's line, at ε 1e-9:

| walked | answer |
|---|---|
| short, then long | escalates on `ChordSide` |
| long, then short | smooth |

`crates/profile/README.md`, "Profile tangency", promises one reading by
the shorter arm, and the function's own comment says that it "does not
depend on which way the loop is traversed".

**The sweep asks the same question the same way**: `swept::cosurface`
(`crates/sweep/src/swept.rs`) decides whether two lines sweep one wall by
the next chord's far end against the previous line. By reading, and not
run, the pair above at 50ε is then two walls walked one way and one wall
walked the other.

## What would close it

- For two lines there is one question. The shorter line's far end stands
  `sin φ` times the shorter length off the longer one's carrier, which is
  the joint's turn over the shorter arm. So a smooth joint of two lines
  that does not reverse shares a carrier, and nothing more is asked. Two
  arcs keep their own identity question, which reads alike both ways.
- The sweep reads that verdict and asks nothing of its own, as its
  README's "Walls: one per run" says.
- A merged wall takes its first piece's direction today
  (`Traversed::continued`). Started from the short piece, it would miss
  the far end by the 50ε, so the run needs its chord's direction, or its
  longest piece's.
