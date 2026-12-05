# M22e additions — the affine reading on the three-parameter plate; which variables the blocking node reads

Tree: `boxfinish/probe-2` @ the merge of `boxfinish/probe-switch-off` 6606b2b109. Answer-only is on throughout; the document is
M22e's widened plate (r = `hole_r`, depth, x = `hole_x`), `max_leaves` 256. **Measured** unless marked *inferred*.
Data: `probe/m22e/arm4/`.

The arms, as in `M22c-ARM4-REPORT.md` (`BOXFINISH_M22_ON=1` alone is inert):
- **control** = `BOXFINISH_M17=/dev/null`; its leaves equal M22e's OFF in every drive below;
- **arm 4** = control + `BOXFINISH_M22_ON=1`;
- **arm 4b** = arm 4 + `BOXFINISH_M22B_ON=1`.
All are the same session and build.

## Members: none differ
- The lattice replay (100 or 125 members per drive) is all equal in every arm.
- I also rebuilt every leaf that arms 4 and 4b certify at its centre and every corner: 1,076 distinct `f64` members (test
  `p2e_points`), **all equal** to the nominal vector.

## 1. Leaves, certified share, what the leaves end on (control / arm 4 / arm 4b)

| drive | control (= OFF) | arm 4 | arm 4b |
|---|---|---|---|
| r,depth ± 0.1 | 100 leaves, whole | 100, whole | **15, whole** |
| r,x ± 0.1 | 36, whole | 16, whole | **14, whole** |
| r,depth,x ± 0.05 | 160, whole | 160, whole | **14, whole** |
| r,depth,x ± 0.1 | 256: 25% certified, 75% `Budget` (OFF at 1,024: 82%) | 256: 25%, 75% `Budget` | **116, whole** |

What each drive bisects on, and what its `Budget` leaves end on:
- **control, triple ± 0.1:** bisects on `dihedral_sign` 235, `props_chart_junction_closed` 176, `props_chart_loop_whole` 32;
  `Budget` leaves end on `dihedral_sign` 96 and junction 96.
- **arm 4, triple ± 0.1:** bisects on junction 291, `props_chart_loop_turns` 88, `props_chart_loop_whole` 64; `Budget` leaves end
  on junction 128, loop_turns 32, loop_whole 32.
- **arm 4b, triple ± 0.1:** bisects on `positive_volume_exact` 111 and `carrier_endpoint_start` 4; no `Budget`.
- **pairs:** arm 4 replaces r,x's `dihedral_sign` (33) with junction (11). Under 4b every pair bisects only on
  `positive_volume_exact`.

The affine reading of undecided asks (arm 4) removes `dihedral_sign`, as the form reading did, and certifies no more of the
triple. **The invalid-margin reading (4b) is what moves it**:
- every junction and `props_chart_loop_*` ask is an INVALID margin (next section), and 4b answers them;
- the triple at ± 0.1 then certifies whole in 116 leaves, against 25% at 256 leaves (and 82% at 1,024) OFF;
- the pairs need 14 or 15 leaves instead of 36 to 100.

### Seconds per evaluated leaf (same session)
| drive | control | arm 4 | arm 4b |
|---|---|---|---|
| r,depth ± 0.1 | 1.23 s × 199 = 245 s | 1.20 × 199 = 239 s | 1.30 × 29 = 38 s |
| r,x ± 0.1 | 0.76 × 71 = 54 s | 1.98 × 31 = 61 s | 2.12 × 27 = 57 s |
| triple ± 0.05 | 1.14 × 319 = 364 s | 2.54 × 319 = 811 s | 1.85 × 27 = 50 s |
| triple ± 0.1 | 0.73 × 511 = 375 s (25%) | 1.61 × 511 = 825 s (25%) | 1.52 × 231 = 350 s (whole) |

On this document the affine reading costs 1.6 to 2.6× per leaf. That is far above the 3–7% it costs on the tilted cut (M22c arm
4). Under 4b the drives end sooner.

## 2. Which variables the blocking node reads (OFF, triple ± 0.05 and ± 0.1)
- `Doc::free_reads`: every bisect's deciding node is **node 21, the Extrude, which reads all three** (r, depth, x: variable ids 1, 2, 3 in declaration order). Node 13, the
  Profile, reads r and x. So the split rule (PR 7458: the relatively widest variable among those the node reads) chooses among
  all three, as in M22e.
- Tally of bisects by (predicate, axis cut):
  - ± 0.05: junction on depth 72, r 32, x 24; `dihedral_sign` on x 12, depth 6, r 5; loop_whole on r 4, depth 4.
  - ± 0.1 (1,024 leaves): junction on depth 304, x 238, r 210, plus 260 `Budget` leaves; `dihedral_sign` on x 130, depth 65,
    r 40.
- **`dihedral_sign` does not move with depth**: a depth cut leaves both children's margin exactly as wide as the parent's.
  Widest child over parent, ± 0.1 (n = 65 / 40 / 18):

  | axis cut | median | range |
  |---|---|---|
  | depth | 1.000 | 1.000 (every cut) |
  | r | 0.39 | 0.23 to 0.47 |
  | x | 0.016 | 0.006 to 0.04 |

  - Examples at ± 0.05:
    - [r, depth, x] all ± 0.05, cut r: [−28.1, 729.5] → [−9.54, 211.7] and [−1.06, 76.4];
    - then cut depth: [−9.54, 211.7] → [−9.54, 211.7] twice;
    - then cut x: → [−0.069, 8.78] twice.
  - Every depth cut on a `dihedral_sign` bisect leaves both children bisecting on it again (130 of 130 at ± 0.1). So for this
    predicate the depth cuts are wasted: the margin reads r and x only, while its node reads depth too.
- **The junction margin is not a number**, so no narrowing can be read. What its children do after a cut, ± 0.1:

  | axis cut | children certified | children still on junction |
  |---|---|---|
  | depth | 464 of 608 (76%) | 144 |
  | x | 264 of 476 (55%) | 212 |
  | r | 36 of 420 (9%) | 384 |

  So depth is the axis that settles the junction. *Inferred:* it is the junction's own variable, and the ¹⁄₁₆ on depth is
  needed by the junction, not caused by `dihedral_sign`. Neither predicate's undecided leaves would be helped by a different
  choice among the node's reads for both at once: `dihedral_sign` wants x, the junction wants depth.

## 3. The open issue, in one line
**Yes: these are that issue's asks.** Every `props_chart_junction_closed` ask here has `MarginDiag(Invalid)`: 476 across M22e's first OFF run
(every mask, ± 0.05 and ± 0.1), 1,012 in the triple's 1,024-leaf drive. It is a margin that is not a number, not a number of the wrong
width. Not checked: whether it is face 7v1, as the issue records.

## Not run
- `M22_ON=2` / `M22B_ON=2` (the form as fallback).
- Arm 4b with more than three parameters or wider than ± 0.1.
- Which sub-expression makes the junction's margin invalid.
