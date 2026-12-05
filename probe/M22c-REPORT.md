# M22c — the side reader, compared (arms 1 to 3)

Tree: `boxfinish/probe-2` = `boxfinish/probe-switch-off` (d9ed5c7ecc) + this probe; dev profile, local, one job at a time.
**Answer-only (`BOXFINISH_M20_ANSWER_ONLY=1`) on in every arm.** Arm 1 = the riding ray; arm 2 = + form reading
(`BOXFINISH_M16=/dev/null BOXFINISH_M16_STEPS_MAX=7 BOXFINISH_M16_ON=7`); arm 3 = one ray for every member, **the probe tree's
hand collapse** (`BOXFINISH_M14_FIX=1`: aim and direction replaced by the middles of their enclosures just before the cast; the
start stays a lane value). I did not port PR 7848: the probe tree already has its bodies through M14's harness. Arm 4 runs from the
same scripts with `ARMS=4 ARM4_ENV="..."`. **Measured** unless marked *inferred*. Raw data, tabulators and scripts: `probe/m22c/`.

## Wrong sides: none
No wrong side in any arm. Fixtures: 5 bodies × 9 widths × 3 arms, each aim and the reader against 100 `f64` members evenly
across the box, 13,500 member builds. Cut: 100 members across the root per drive, replayed at `f64` wherever a certified leaf
holds them: 2,534 replays (plus 523 in a repeat run), all equal to the witness's vector.

## 1. Widest box at which each aim reads its side (half-widths 0.05, 0.1, …, 0.45; next width and its stop in brackets)

The slab is the extrude door's unit slab (sweep example). `lined` is `lined_brick`, `brick` is `brick_at` (no edge lines stated); the
tilts are `tilted` at (0.3, 0.2) and (−0.45, 0.6). Each reading is contiguous from 0.05: no aim reads at a width beyond its first
stop. `sai_` = `side_at_infinity_`.

| body | aim | arm 1 riding | arm 2 + form | arm 3 fixed |
|---|---|---|---|---|
| slab = lined (identical rows) | top cap | 0.3 (`sai_order`) | 0.45 | 0.45 |
| | bottom cap | 0.45 | 0.45 | 0.45 |
| | 4 walls | 0.05 (`sai_edge`) | 0.05 (`sai_edge`) | 0.2 (`sai_winding`) |
| | reader | 0.45 | 0.45 | 0.45 |
| brick | top / bottom | 0.15 (`sai_advance`) / 0.2 (Graze) | same | same |
| | 4 walls | – (`sai_edge`) | – (`sai_edge`) | 0.05 (`sai_advance`) |
| | reader | 0.2 | 0.2 | 0.2 |
| tilt (0.3, 0.2) | top / bottom | – (`sai_winding`) / 0.05 (`sai_winding`) | 0.05 / 0.05 | 0.15 / 0.05 |
| | walls −y, −x | – (`sai_edge`) | – (`sai_winding`) | 0.1 (`sai_advance`) |
| | walls +y, +x | – (`sai_edge`) | – (`sai_edge`) | – (Graze) |
| | reader | 0.05 | 0.05 | 0.15 |
| tilt (−0.45, 0.6) | top / bottom | – (`sai_edge`) / 0.05 | – / 0.05 | 0.15 (`sai_winding`) / 0.05 |
| | walls +y, −y, +x, −x | – (`sai_edge` or `sai_winding`) | – | 0.05 / 0.1 / 0.1 (Graze) / – (`sai_edge`) |
| | reader | 0.05 | 0.05 | 0.15 |

- At the same widths these agree with M14's fixed column and with PR 7848's table. Its walls at 0.2 and its tilt readers at
  0.15 to 0.25 are the hand collapse's numbers too. *Inferred:* the place 7848 builds reads as the hand collapse does on these bodies.
- The form reading (arm 2) moves only the axis-aligned top cap (0.3 → 0.45) and the gentler tilt's top (– → 0.05). It turns some
  tilted walls' stop from `sai_edge` to `sai_winding` without making them read.

## 2. The fixed line's own limit (arm 3)
I cast each fixed line (the hand collapse's aim, direction and start, at their middles) at 100 `f64` members. The crossings are my
own plane-and-polygon test (`side_reader::p2_crossed`), not the kernel's.
- **slab, lined, brick: no face stops being crossed, at any width.** Every wall line enters its wall and leaves through the
  opposite wall for all 100 members, to 0.45. Its clearance under the lowest member's top cap shrinks: lined 0.186 (0.05), 0.173
  (0.2), **0.158 (0.25, where it stops reading)**, 0.083 (0.35), 0.008 (0.45). On `brick_at` it stays at 0.21 to 0.30, because the
  aim is placed lower. So the stops at 0.25 (`sai_winding`) and 0.1 (`sai_advance`) are **not** members crossing differently. They
  are the turn of a face the line never crosses, read over the box (as 7848 says: the top cap, 7° off the ray).
- **The tilts: yes.** On tilt (−0.45, 0.6) the top cap's line enters through the top for 100 members to 0.2. At 0.25 it enters
  through the top for 17 members and through wall +x for 83, and **from 0.3 on it misses every member**. The +y wall's line is
  split 47 / 53 at 0.1. Lines start missing every member at +x 0.15, +y 0.2, top and −x 0.3, −y 0.35; from 0.3 on four of its six lines
  miss. Tilt (0.3, 0.2): the top line misses 36 of
  100 members at 0.45, and walls −y and +x miss every member from 0.3 and 0.4. The bottom lines start leaving through a wall for
  some members at 0.35 to 0.45.
  The cause: the middle of a tilted face's aim enclosure leaves the face as the box widens (aim z below 0 on tilt (−0.45, 0.6) from
  0.35). A line that crosses nothing has count 0; in these runs no such aim was read as a side. These lines' readings had all
  stopped at narrower widths already.

## 3. The tilted Boolean cut (`m19_tilted_cut`, `max_leaves: 64`)
Format: certified leaves (volume) / `Budget` leaves (volume) / splits. No other refusal kind occurs in any arm: no `FlipCrossing`,
sliver or flip.

| half | arm 1 riding | arm 2 + form | arm 3 fixed |
|---|---|---|---|
| 0.05 | 8 (1) / 0 / 7 | 2 (1) / 0 / 1 | = arm 1 |
| 0.1 | 16 (1) / 0 / 15 | 4 (1) / 0 / 3 | = |
| 0.15 | 27 (1) / 0 / 26 | 8 (1) / 0 / 7 | = |
| 0.2 | 40 (1) / 0 / 39 | 9 (1) / 0 / 8 | = |
| 0.25 | 51 (1) / 0 / 50 | 15 (1) / 0 / 14 | = |
| 0.3 | 61 (0.977) / 3 (0.023) / 63 | 18 (1) / 0 / 17 | = |
| 0.35 | 55 (0.859) / 9 (0.141) / 63 | 29 (1) / 0 / 28 | = |
| 0.4 | 48 (0.750) / 16 (0.250) / 63 | 43 (0.957) / 21 (0.043) / 63 | = |
| 0.45 | 43 (0.672) / 21 (0.328) / 63 | 37 (0.895) / 27 (0.105) / 63 | = |

- Certified volume over the 9 drives: arm 1 8.258, arm 2 8.852, arm 3 8.258. ± 0.2 and ± 0.4 agree with M20's answer-only
  columns (OFF 40 / 48, ON 9 / 43).
- **Arm 3 equals arm 1 leaf for leaf**, because the side reader does not limit this document. At ± 0.1, traced, 124 aims are
  cast in each arm and every one reads `Side(Out)` (106 on one face, 18 on another). The escalations inside them are
  `sai_advance` 32 / 32, `sai_edge` 20 / 16, `sai_edge_span` 16 / 16 (arm 1 / arm 3); answer-only drops them.
- What the cut bisects on (re-run at ± 0.25 and ± 0.45 with the full predicate printed):
  - arm 1 at ± 0.45: `bool_join_nearest` 63, `curve_pair_span_end_chord` 11, `positive_volume_exact` 3, `enters_material` 3,
    `plane_eq_parallel` 2, `bool_pierce_sector_side_curved` 2;
  - arm 2 at ± 0.25: `positive_volume_exact` 6, `sector_reflex` 6, `bool_pierce_sector_side_curved` 2. At ± 0.45 the
    `bool_join_nearest` bisects (59) come back, plus `sector_reflex` 11.
  - No side-reader predicate appears.

## 4. Leaf time (same session, same build, dev profile, 4 cores, one job at a time)
- Cut, all 9 drives: arm 1 787 leaves, 521.7 s (mean 663 ms); arm 2 417 leaves, 343.2 s (823 ms); arm 3 787 leaves, 546.3 s
  (694 ms). The re-run at ± 0.25 / ± 0.45 gives arm 1 704 / 614 ms, arm 2 1,086 / 718 ms, arm 3 716 / 644 ms, so run-to-run
  noise is about ±5%. Arm 3 is 3 to 5% slower than arm 1 in both runs on identical leaves. Arm 2 costs 25 to 50% more per leaf
  and needs about half the leaves.
- Fixtures, the boxed reading alone (`p2_report`'s aims plus the reader, member builds excluded), 9 widths summed. Arm 1 / 2 / 3,
  seconds: brick 2.12 / 11.2 / 2.13; lined 1.59 / 2.44 / 1.51; slab 1.51 / 3.13 / 1.48; tilt (0.3, 0.2) 2.61 / 4.11 / 2.33;
  tilt (−0.45, 0.6) 2.65 / 5.40 / 2.30.

## Not run / caveats
- **Arm 4** (the first lane's first-order reading): waits on your word; harness ready.
- PR 7848's own build (`LinePlace`) was not run. Arm 3 is the hand collapse, which differs from 7848 in the turn-along-the-ray
  edits (B2) and in point 4 (unplaced marks). 7848's "bottom cap 0.45 → 0.25 without point 4" row therefore has no counterpart
  here: the bottom cap reads to 0.45 in arm 3.
- Fixture widths are a 0.05 grid; "widest" is the last width of the grid read without a gap.
- The fixed-line crossing test treats each face as its loops' vertex polygons (exact for these planar bricks). It is not the
  kernel's crossing walk.
- Fixtures have no drive (no document), so certified / refused / volume there are the aims' readings, not leaves.
- Kernel defects off the question: none seen.
