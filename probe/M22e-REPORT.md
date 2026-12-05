# M22e — one box of three parameters

Tree: `boxfinish/probe-2` (= `boxfinish/probe-switch-off` d9ed5c7ecc + probe), dev profile, local, one job at a time.
Answer-only (`BOXFINISH_M20_ANSWER_ONLY=1`) on throughout. OFF = the probe tree as is; ON = the form reading
(`BOXFINISH_M16=/dev/null BOXFINISH_M16_STEPS_MAX=7 BOXFINISH_M16_ON=7`). **Measured** unless marked *inferred*.
Probe `editor-core/tests/boxfinish_p2_probe.rs` (`p2e_plate`). Data and tabulator: `probe/m22e/`.

## The document: widened, not found
No editor-core drive has three independent dimensions in one document: the four-distribution clearance files declare them across
several documents. I widened `m10_3_driver_interval`'s `two_param_plate`, a verb-built 2×2 plate with a round hole, extruded
(`Profile` + `Extrude`).
- Its two parameters are kept: the hole's radius `hole_r` (0.25) and the extrude's `depth` (0.5).
- **Added**: the hole's centre `x` as a third free variable, `hole_x` (1.0). The circle's centre was the constant `len(1.0)`.
- Each parameter is uniform `± half`. A mask picks which vary (1 = varies, order r, depth, x), so the 1-, 2- and 3-parameter
  drives are the same document.
- `max_leaves` 256 unless stated.
- Soundness: members on a lattice through the root (100, or 125 = 5³), each replayed at `f64` where a certified leaf holds it.
  **All equal to the witness's vector** (4,108 replays across every drive below, OFF and ON; none differs).

## 1. Leaves to certify the whole box, and certified share (OFF; ON where it differs)

| half | r | depth | x | r,depth | r,x | depth,x | **r,depth,x** |
|---|---|---|---|---|---|---|---|
| 0.02 | 1 | 2 | 1 | 4 | 1 | 2 | **6** |
| 0.05 | 1 | 4 | 2 (ON 1) | 16 | 8 (ON 4) | 16 | **160** |
| 0.1 | 2 | 8 | 4 (ON 2) | 100 | 36 (ON 16) | 64 | **budget 256: 25% certified (64 leaves) / 75% `Budget`; budget 1,024 (OFF): 82.2% certified (764 leaves) / 17.8% `Budget`** |

- Every 1- and 2-parameter drive certifies the whole box within 256 leaves, OFF and ON. The 3-parameter box certifies whole at
  ± 0.02 and ± 0.05 and not at ± 0.1. An earlier 64-leaf trial at ± 0.05 certified 50%.
- No refusal other than `Budget` occurs: no flip, no sliver. Certified + `Budget` = 1 in every drive.

## 2. Does the certified share fall the way the two-parameter drives predict? No: faster
- *Prediction (inferred, a separable model):* if each parameter needs k_i pieces, a pair needs k_i·k_j leaves and the triple
  needs k_r·k_d·k_x = √(product of the three pairs' leaves).
  - ± 0.02: √(4·1·2) = 2.8, against **6** measured.
  - ± 0.05: √(16·8·16) = 45, against **160**.
  - ± 0.1: √(100·36·64) = 480, against **more than 1,024** (82% certified at 1,024).
  - The triple costs 2.1 to 3.5× the pairs' prediction, and more than 2.1× at ± 0.1.
- A second model, also *inferred*, also under-predicts. Because the split rule bisects the relatively widest axis (ties to the
  lowest index), every axis is cut about as often as the axis that needs it most. Then leaves ≈ k_max^d: at ± 0.05 the single
  `depth` needs 4 pieces, so 4² = 16 for the pairs (measured 16, 8, 16) and 4³ = 64 for the triple (measured 160).
- Narrowest certified leaf, as a fraction of the root per axis (r, depth, x):
  - pairs at ± 0.05: ¼ on each axis;
  - triple at ± 0.05: ⅛, ⅛, ¼;
  - triple at ± 0.1: 1/16 on all three axes.
  The triple's leaves must be finer on r and depth than any pair needed. *Inferred:* the hole's chart predicates (below) read r
  and x together, and a box wide in both is wider in what they read.
- At a fixed budget the certified share falls from 1 (1 and 2 parameters) to 0.25 (3 parameters) at ± 0.1.

## 3. Which predicates the undecided leaves end on

| drive | bisects on (count over the drive) | its `Budget` leaves end on |
|---|---|---|
| r,depth,x ± 0.1, 256, OFF | `dihedral_sign` 235, `props_chart_junction_closed` 176, `props_chart_loop_whole` 32, `carrier_endpoint_start` 4 | `dihedral_sign` 96, `props_chart_junction_closed` 96 |
| same, 1,024, OFF | `props_chart_junction_closed` 1,012, `dihedral_sign` 235, `props_chart_loop_whole` 32, `carrier_endpoint_start` 4 | `props_chart_junction_closed` 260 |
| same, 256, ON | `props_chart_junction_closed` 291, `props_chart_loop_turns` 88, `props_chart_loop_whole` 64, `carrier_endpoint_start` 4 | `props_chart_junction_closed` 128, `props_chart_loop_turns` 32, `props_chart_loop_whole` 32 |
| r,depth,x ± 0.05 OFF / ON | `props_chart_junction_closed` 128 / 143, `dihedral_sign` 23 / 0, `props_chart_loop_whole` 8 / 8, `props_chart_loop_turns` 0 / 8 | none |
| pairs, ± 0.1 OFF | r,depth: `props_chart_junction_closed` 90; r,x: `dihedral_sign` 33; depth,x: `props_chart_junction_closed` 48 + `dihedral_sign` 15 | none |

- The form reading removes every `dihedral_sign` bisect (r,x at ± 0.1: 36 → 16 leaves; the 3-parameter box at ± 0.05: 23 → 0).
  It leaves the `props_chart_*` family. On the triple ON trades `dihedral_sign` for `props_chart_loop_turns` and certifies no
  more: 64 of 256 either way, the same 160 leaves at ± 0.05.
- No side-reader predicate and no Boolean predicate appears. This document has one solid and no Boolean.

## 4. Leaf time (same session and build)
- OFF mean per evaluated leaf: 1 parameter 0.6 to 1.9 s; 2 parameters 0.67 to 1.0 s; 3 parameters 0.65 to 0.98 s.
- ON is 1.4 to 4.1× OFF per leaf (the single-parameter drives are the most expensive). Triple at ± 0.05: 297 s → 506 s for the same 319 evaluations. Triple at ± 0.1 (256):
  330 s → 940 s.
- Wall time to certify the whole box at ± 0.05, OFF: pairs 13 to 30 s; triple 297 s. At ± 0.1 the triple's 1,024-leaf drive
  took 1,804 s and still had 18% outstanding.

## Not run
- ON at ± 0.1 with 1,024 leaves, and ON for the two pairs at ± 0.02 (r,x and depth,x). Wider boxes than ± 0.1.
- More than three parameters, and any other document. No study document (two-hole plate, bracket…) was widened.
- Leaf-time noise was not re-measured here. M22c's repeat on the cut gave ±5%.
- No kernel defect seen.
