---
id: a-cut-by-two-bars-a-few-tolerances-off-their-seat-refuses-edge-in-face
kind: issue
title: A cut by two long bars turned 5 to 10 tolerances off their seat refuses EdgeInFace (Crossed), whose text calls it a kernel defect
status: open
opened: 2026-12-25
priority: P3
cost: M
refs: [a-cut-of-two-overlapping-pieces-refuses-where-a-third-ties-an-edge-of-one-to-a-face-of-the-other]
---

Found on `scalar/an-op-joins-two-pieces-that-may-lie-on-each-other-fixes`
(2026-12-25), from a run probe at the default ε (1e-9).

The tool is two bars as one operand, neither on the other's record: the lower
`x` ±4, `y` ±0.05, `z` −1 to 0, and the upper `x` ±3.9, `y` ±0.04, `z` 0 to 1,
turned by `k ε` about the `x` axis. The target is a brick ±9 that holds both.
What `target ∖ tool` answers:

| `k` | answer |
| --- | --- |
| 1, 2 | `Escalated { Coincidence(Sectors) }` |
| 5, 10 | `EdgeInFace { gap: Crossed }` |
| 15, 20, 24 | `JoinedRestUnread` at the result gate (`Ok`, with a crack, before that branch) |

The refusal is loud and the answer it stops is no valid one: the two bars lie
within half a tolerance of each other over the seat. What is wrong is the
text. `EdgeInFaceGap::Crossed` (`crates/topo/src/boolean/slit.rs:343`) says
that no Boolean result holds such an edge and calls it a kernel defect to
report, and here an input a few tolerances out of true reaches it. Not traced
past that: which edge and face of the result they are was not looked up.

`work/bypiece/a-cut-of-two-overlapping-pieces-refuses-where-a-third-ties-an-edge-of-one-to-a-face-of-the-other.md`
is the same refusal, where a third piece's records tie the edge to the face.
Here there are two pieces and no record.

## Done when

The cut at `k` 5 and 10 answers as it does beside it, by an escalation or by
the seat, or the refusal names the input and not a defect.
