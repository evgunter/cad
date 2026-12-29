---
id: a-graze-at-the-least-epsilon-spends-the-settles-count-on-two-in-five
kind: issue
title: A graze at the least ε spends the settle's whole count on two settles in five, and keeps their states
status: open
opened: 2026-12-27
priority: P3
cost: M
---

`settle_with` (`crates/geom-brep/src/ssi/march.rs`) ends a settle at its target or
at its count of 256 corrections (`SSI_NEWTON_ITERS`), and by nothing else. At the
least ε the target is 1.4e-14 m, near the rounding of the wall's own point. A
settle beside a graze gets its residual within ε there and never meets the
target, so it spends the count and its lowest state is kept.

The review of PR 11815 counted it (`review/settle-idle-rule/report.md` at
`ddc76748ce`, N1):

| ε | set | settles | spend the 256 | of these, kept |
|---|---|---|---|---|
| 1e-6 | 384 strips, 63 grazing operations | 358,621 | 0 | 0 |
| 1e-6 | 198 plates | 37,278 | 690 | 54 |
| 1e-6 | one march that ran for 20 minutes on a draft | 42,754 | 998 | 998 |
| 1e-9 | 432 strips | 186,381 | 58 | 16 |
| 1e-9 | 63 grazing operations | 11,814 | 102 | 6 |
| 1.37e-12 | 432 strips | 152,671 | **65,780** | **65,280** |
| 1.37e-12 | 6 rods at a waist | 32,661 | 0 | 0 |

**What it costs.** On the 134 strips at the least ε that main and the change both
answer with one loop, the settles are the same 47,417, and the corrections go from
128 thousand to 6.99 million, 55 times. The time went from 86 s to 349 s on a
shared machine, so several times and no closer. No answer is lost by it, and
ordinary rods do not see it.

## The question

May a settle whose lowest state could already be kept end when its corrections
stop helping, without losing the place? The residual alone cannot say: beside a
touch it stays within ε while the place still moves, and a settle ended there
stood 95 ε from its crossing
(`a-settle-still-converging-beside-a-touch-is-ended-by-two-idle-corrections`).
