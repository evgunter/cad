---
id: a-body-that-touches-itself-records-otherwise-over-a-box-when-it-is-cut
kind: issue
title: An intersection or a difference of a body that touches itself records otherwise over a box than at its members, and leaves readings open
status: open
opened: 2026-12-27
priority: P2
cost: M
---

**The document**: prisms over `z` 0 to 1. The unit block, and a clasp `(-1,-2) (3+t,-2) (3+t,2) (1,2) (1,1) (2,1) (2,-1)
(0,-1) (0,0) (-1,0)` that touches it along two of its upright edges. `held` is their union: two solids. `t` runs over
±1e-4 as `Sym<Interval>`, with the shipped rules, 4,096 terms and degree 128. It moves the clasp's far side alone.

**What parts.** Every intersection and difference of `held` with a body that meets it, either way round: the block, the
clasp, half the block, and `held` itself. Each answers as its members do. Each parts at verdict 2,031, where a member
records `LinkRead::Wedge` negative and the box records it positive. For `held` and the block's intersection:

| | verdicts | left open |
|---|---|---|
| at a member | 28,037 | 0 |
| over the box | 28,013 | 16 |

The unions record whole, and so do the operations of the block and the clasp before they are united.

**Seen** at 7ad244c884 (PR 11872), and it is older than the question that PR changes: the operations that answer there
part at the same verdict. Main was not run. What asks the wedge was not traced.

**On main `f9cddb2fbd` still**, which has PRs 11868 and 11903 in that reader (run once on this row's branch, against the
member at `t = 0`): `held ∩ held`, the block's intersection with `held` and `held` less the block part at verdict 1,966,
where the member records the wedge zero and the box negative. The box is 32, 16 and 16 verdicts short, and leaves as
many readings open.

**Done when** the intersections and differences record whole.
