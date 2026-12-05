# M22c arm 4 — the first-order (affine) reading answering, on M22c's grid

Tree: `boxfinish/probe-2` with `boxfinish/probe-switch-off` @ 6606b2b109 **merged** (e58f3238e2; one conflict, in
`boxfinish_m19_probe.rs`, where both probe blocks are kept). The fixtures, grid (0.05 … 0.45), 100-member casts and cut drives are
arms 1–3's. Answer-only is on in every arm. **Measured** unless marked *inferred*. Data: `probe/m22c/arm4/`.

## Correction first: `BOXFINISH_M22_ON=1` alone is inert
The affine reading answers only inside `m16::probe17`, which runs only under `m17_mode()`, i.e. with `BOXFINISH_M17=<file>` or
`BOXFINISH_M17_ON` set. On brick and tilt (0.3, 0.2) at ± 0.25 / ± 0.45, `M22_ON=1` alone reads exactly as arm 1. So the arms are:
- **arm 4** = `BOXFINISH_M17=/dev/null BOXFINISH_M22_ON=1`;
- **arm 4b** = arm 4 + `BOXFINISH_M22B_ON=1`;
- **control** = `BOXFINISH_M17=/dev/null` alone. The sink also computes the centred reading on every undecided ask without
  answering. The control's leaves and readings equal arm 1's everywhere (fixtures and cut), and it gives the cost baseline.

## Wrong sides and members: none wrong
- Fixtures: 0 wrong over 100 members × 9 widths × 5 bodies, in arms 4, 4b and control.
- Cut: 100 members across the root per drive, plus 7 `f64` rebuilds of every certified leaf (903 per arm): **all equal** to the
  witness's vector. That covers every leaf arm 4 certifies and arm 1 does not: 1 at ± 0.3, 3 at ± 0.35, 14 at ± 0.4, 11 at ± 0.45.

## 1. Widest half-width each aim reads its side (arms 1 / 2 / 3 / 4 / 4b)

| body | reader | top | bottom | walls |
|---|---|---|---|---|
| slab = lined | 0.45 in all | 0.3 / 0.45 / 0.45 / 0.45 / 0.45 | 0.45 in all | 0.05 / 0.05 / 0.2 / 0.05 (`sai_winding`) / 0.1 (`sai_edge`) |
| brick | 0.2 / 0.2 / 0.2 / **0.45 / 0.45** | 0.15 / 0.15 / 0.15 / 0.2 / 0.2 | 0.2 / 0.2 / 0.2 / 0.45 / 0.45 | – / – / 0.05 / 0.05 / 0.1 |
| tilt (0.3, 0.2) | 0.05 / 0.05 / 0.15 / **0.3 / 0.45** | – / 0.05 / 0.15 / 0.05 / 0.45 | 0.05 / 0.05 / 0.05 / 0.3 / 0.4 | best wall –/–/0.1/0.05/0.1 |
| tilt (−0.45, 0.6) | 0.05 / 0.05 / 0.15 / **0.15 / 0.45** | – / – / 0.15 / – / 0.45 | 0.05 / 0.05 / 0.05 / 0.15 / 0.3 | best wall –/–/0.1/0.05/0.1 |

- Probe 1's table, on its grid 0.05 / 0.1 / 0.25 / 0.45, is **confirmed** on mine: arm 4's reader reads brick to 0.45,
  tilt (0.3, 0.2) to 0.25 (0.3 here) and tilt (−0.45, 0.6) to 0.1 (0.15 here); arm 4b reads every body at 0.45.
- Arm 4 moves the readers through the caps, not the walls. The walls' stop becomes `sai_winding` (4) or `sai_edge` (4b) one
  width on.

## 2. The tilted cut (64 leaves): certified (volume) / FlipCrossing (volume) / Budget (volume) / splits

| half | arm 1 (= arm 3 = control) | arm 2 (form) | arm 4 = arm 4b |
|---|---|---|---|
| 0.05 … 0.25 | whole, 8 … 51 leaves | whole, 2 … 15 | whole, 2 / 4 / 8 / 9 / 13 leaves |
| 0.3 | 61 (0.977) / – / 3 (0.023) | whole, 18 | **whole, 16** |
| 0.35 | 55 (0.859) / – / 9 (0.141) | whole, 29 | **whole, 18** |
| 0.4 | 48 (0.750) / – / 16 (0.250) | 43 (0.957) / – / 21 (0.043) | **31 (0.9995) / 4 (0.0001) / 29 (0.0004)** |
| 0.45 | 43 (0.672) / – / 21 (0.328) | 37 (0.895) / – / 27 (0.105) | **28 (0.944) / 9 (0.055) / 27 (0.0007)** |

- Certified volume over the 9 drives: arm 1 8.258, arm 2 8.852, **arm 4 8.944**. Arm 4b is identical to arm 4 leaf for leaf: no
  invalid margin is reached on the cut. ± 0.45 reproduces probe 1 (0.944, 28 leaves, 9 flips).
- **The flips are real (measured).** They are named turned decisions: `bool_join_nearest` and `enters_material`, both at node 57.
  - Tilted-cut members rebuilt at `f64`: offset ≤ 0.399575 equals the witness's vector; ≥ 0.399576 differs (tested 0.399576 …
    0.449, 21 points). The transition lies in (0.399575, 0.399576).
  - *Inferred:* this is the tool polygon's vertex (2, 0.9) meeting the cut wall's pivot (lift 0.9 = offset 0.4 makes the
    wall horizontal), reached at `f64` about 4e-4 early.
  - Arm 4's highest certified leaf ends at 0.3995728, 2.4e-6 below the transition; its end member equals the witness's.
  - Arms 1, 2, 3 certify nothing in [0.3995, 0.4002].
  - **This corrects M19/M21's "no real flip in the range driven"**: the ± 0.4 box holds (0.399576, 0.4], where members differ. It
    was refused as `Budget` then, so no certificate was wrong.
- What arm 4 bisects on at ± 0.45: `bool_join_nearest` 54, `positive_volume_exact` 12, `enters_material` 11, `sector_arm` 11,
  `plane_eq_parallel` 2. At ± 0.05 to ± 0.35: `sector_arm` and `positive_volume_exact` only.

## 3. Leaf time (same session and build)
- Cut, 9 drives: arm 1 787 leaves, 521.7 s (662 ms); control 787, 501.1 s (636 ms); **arm 4 387, 262.9 s (679 ms); arm 4b 387,
  260.2 s (672 ms)**; arm 2 417, 343.2 s (823 ms).
- So the affine reading costs about 3 to 7% per leaf over the same instrumentation and halves the leaves. The form reading
  costs about 30% per leaf.
- Fixtures, boxed reading only, 9 widths summed, seconds (control / arm 4 / arm 4b): brick 3.36 / 2.79 / 2.67, lined 1.96 / 1.88 /
  1.97, slab 2.08 / 2.04 / 2.06, tilt (0.3, 0.2) 3.85 / 2.46 / 2.16, tilt (−0.45, 0.6) 3.94 / 2.87 / 2.29.
- The M17 sink's own cost shows on the fixtures (arm 1: 2.12, 1.59, 1.51, 2.61, 2.65).

## 4. The wall trace (lined brick ± 0.25, arm 3), as asked
- The wall's ray stops on `side_at_infinity_winding` at **FaceKey(1v1), the top cap**: the F23 door's (|turn| − π)·reach,
  enclosure [−5.11, 0.030] (Invalid from ± 0.35).
- Order: the ray reads the top cap's plane crossing; its advance against the start escalates (`sai_advance` [−2.82, 0.015],
  twice); then the cap's winding at that crossing.
- The crossing has y ∈ [−5.52, −1.33], outside the cap for every member. The fixed line crosses the top cap at none of 100
  members. **Measured.**
- Probe switch `BOXFINISH_P2_FORCE_WINDING=FaceKey(1v1)` reads only that face's undecided winding as outside. With it, all four
  walls read `Side(Out)` at ± 0.25, 0.3, 0.35 and 0.45; no later ask stops them; 0 wrong over 100 members each.

## Not run
- Arm 4 with `BOXFINISH_M22_ON=2` / `M22B_ON=2` (the form as fallback).
- PR 7848's own build.
- The tour and corpus under arm 4.
