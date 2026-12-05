# M22e2 — the first-order reading answering on the three-parameter plate

Tree: `boxfinish/probe-2` (`boxfinish/probe-switch-off` @ 6606b2b109 merged). Document: M22e's widened plate, with parameters
r = `hole_r`, depth and x = `hole_x`. `max_leaves` 256; answer-only on; one session and build. **Measured** unless marked
*inferred*. Data: `probe/m22e/arm4/`, `probe/m22e/arm5/`. This consolidates `M22e-ARM4-REPORT.md` and adds the missing pairs.

## The arms
`BOXFINISH_M22_ON=1` alone is inert (M22c arm 4), so:
- **control** = `BOXFINISH_M17=/dev/null`. Its leaves equal M22e's OFF in every drive.
- **arm 4** = control + `BOXFINISH_M22_ON=1`.
- **arm 4b** = arm 4 + `BOXFINISH_M22B_ON=1`.
- The form reading's column ("form") is M22e's ON run, from an earlier session.

## 2. Rebuilds first: none differ
- Every leaf arms 4 and 4b certify was rebuilt at `f64`: its centre and all corners (4 for a pair, 8 for the triple). 1,275
  distinct members (1,076 + 199), all equal to the nominal vector (test `p2e_points`).
- The lattice replays (100 per pair drive, 125 per triple drive) are all equal in every arm.

## 1. Leaves to certify (whole unless stated)

| drive | control (= OFF) | form | arm 4 | arm 4b |
|---|---|---|---|---|
| r,depth ± 0.05 | 16 | 16 | 16 | **4** |
| r,x ± 0.05 | 8 | 4 | 4 | **4** |
| depth,x ± 0.05 | 16 | 16 | 16 | **3** |
| **triple ± 0.05** | **160** | 160 | 160 | **14** |
| r,depth ± 0.1 | 100 | 100 | 100 | **15** |
| r,x ± 0.1 | 36 | 16 | 16 | **14** |
| depth,x ± 0.1 | 64 | 64 | 64 | **7** |
| **triple ± 0.1** | **25% in 256** (82% in 1,024) | 25% in 256 | 25% in 256 | **116, whole** |

**Does the triple come back towards the separable prediction?** The prediction (*inferred* model) is √(product of the three
pairs' leaves); the last column is the triple's measured leaves divided by it.

| arm | ± 0.05: predicted / measured | ratio | ± 0.1: predicted / measured | ratio |
|---|---|---|---|---|
| control | 45 / 160 | 3.5× | 480 / more than 1,024 | > 2.1× |
| form | 32 / 160 | 5× | 320 / more than 256 | — |
| arm 4 | 32 / 160 | 5× | 320 / more than 256 | — |
| arm 4b | 6.9 / 14 | 2.0× | 38 / 116 | 3.0× |

- So arm 4b cuts the leaf counts by about 10× and certifies the triple whole at both widths.
- The triple still costs 2 to 3× the separable prediction. It comes back towards it at ± 0.05 (3.5× → 2×) and not clearly at
  ± 0.1.
- Arm 4 alone, like the form reading, removes `dihedral_sign` and certifies no more of the triple.

## 3. Per bisect on the triple: what the blocker reads
- **Node level** (`Doc::free_reads`): every bisect's deciding node is node 21, the Extrude, which reads r, depth and x. The
  Profile, node 13, reads r and x. So the split rule always chooses among all three.
- **Expression level**, measured by how much each halving narrows the blocking margin: the widest child's width over the
  parent's, the median at ± 0.1.

| blocker (arm) | margin | depth cut | r cut | x cut | so it reads |
|---|---|---|---|---|---|
| `dihedral_sign` (control) | enclosure | **1.000 on all 65 cuts**; all 130 children block again | 0.39 | 0.016 | **two: r and x. Every depth cut it gets is wasted** |
| `props_chart_junction_closed` (control, arm 4) | **not a number** | children certify 464 / 608 (76%) | 36 / 420 (9%) | 264 / 476 (55%) | *inferred* all three, depth most |
| `positive_volume_exact` (arm 4b, the only blocker left) | enclosure | 0.74 | 0.00 (children certify) | 0.61 | three |

- Five-leaf example of `dihedral_sign` at ± 0.05: a cut on r takes [−28.1, 729.5] to [−9.54, 211.7] and [−1.06, 76.4]; a cut on
  depth leaves [−9.54, 211.7] unchanged on both halves; a cut on x gives [−0.069, 8.78] on both halves.
- Under control, 65 of the triple's 1,024-leaf drive's bisects are `dihedral_sign` boxes cut on depth (± 0.1).

## 4. The junction leaves that end on `Budget`
- **Under arm 4b there are none.** The junction and chart-loop asks are answered and no drive ends on `Budget`.
- Under control and arm 4 they are **the "margin that is not a number" row**. Every `props_chart_junction_closed` ask is
  `MarginDiag(Invalid)`: 476 in M22e's first OFF run, 1,012 in the 1,024-leaf drive, 639 in the form-reading run, and arm 4's
  `Budget` leaves (junction 128, loop_turns 32, loop_whole 32).
- What closes them is reading the invalid margin from its expression. That is exactly what `BOXFINISH_M22B_ON=1` adds.
- *Not measured:* which sub-expression is invalid, and whether it is face 7v1 as the issue records.

## 5. Leaf time (same session)

| drive | control | arm 4 | arm 4b |
|---|---|---|---|
| triple ± 0.05 | 1.14 s × 319 = 364 s | 2.54 × 319 = 811 s | 1.85 × 27 = 50 s |
| triple ± 0.1 | 0.73 × 511 = 375 s (25%) | 1.61 × 511 = 825 s (25%) | 1.52 × 231 = 350 s (whole) |
| pairs ± 0.05 | 1.25 / 0.96 / 0.99 s | 1.69 / 2.28 / 1.42 s | 1.31 / 2.39 / 1.80 s |
| pairs ± 0.1 | 1.23 / 0.76 / 0.93 s | 1.20 / 1.98 / 1.39 s | 1.30 / 2.12 / 1.67 s |

Pairs are listed r,depth / r,x / depth,x. On this document the affine reading costs 1.0 to 2.6× per leaf (3–7% on the tilted
cut). Under 4b the triple at ± 0.1 finishes whole in about the time control takes to certify 25%.

## Not run
- `M22_ON=2` / `M22B_ON=2`.
- More than three parameters, or boxes wider than ± 0.1.
- The variable set of each margin's expression read off the graph: I measured it by narrowing, not by walking the graph.
