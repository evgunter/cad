---
id: a-drive-splits-among-its-undecided-nodes-reads-though-the-undecided-margin-reads-fewer
kind: issue
title: A drive splits among the variables its undecided node reads, though the undecided margin may read fewer: every cut along the rest is wasted
status: open
opened: 2026-12-05
priority: P2
cost: M
refs: [a-drive-splits-a-box-along-a-variable-its-undecided-node-does-not-read]
---


A leaf that bisects cuts along a variable its undecided NODE reads
(PR 7458). The undecided decision's own MARGIN may read fewer, and a
cut along a variable the margin does not read cannot narrow it.

## Measured (M22e2, 2026-12-05)

Probe 2, `probe/M22e2-REPORT.md` on `boxfinish/probe-2` at
`29e54a7f00`: the three-parameter plate (fillet radius r, extrude
depth, a profile coordinate x), 256 leaves.

- Every bisect's deciding node is the Extrude, which reads r, depth
  and x, so the split rotates among all three.
- `dihedral_sign`'s margin reads r and x and not depth: across all 65
  depth cuts its width in the child is the parent's (ratio 1.000,
  none narrowed). Each of those cuts doubled the leaves for nothing
  on that decision.
- The junction's check behaves the other way on the same box: 76 % of
  children certify after a depth cut, 55 % after x, 9 % after r.
- With signs and invalid margins read from their expressions, what
  still bisects is `positive_volume_exact`, whose margin's width falls
  by 0.74 per depth cut and 0.61 per x cut and not at all per r cut.

So on this document a third of the cuts for each decision go along a
variable its margin does not read, and which third differs by
decision.

## What needs deciding

What a bisecting leaf reports about the decision that stopped it (the
variables the undecided margin reads; how far each narrows it), and
what the drive's split takes from that. Several undecided decisions
on one leaf can each want another variable. No answer is written
here: the closed row `a-drive-splits-a-box-along-a-variable-its-undecided-node-does-not-read`
settled the node's reads and did not ask about the margin's. Not
measured: how many leaves the plate and the tour's drives would save.
(BOXFINISH orchestrator)
