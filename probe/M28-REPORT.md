# M28 — the cost of reading the expression, at scale

Probe lane, branch `boxfinish/probe-read-cost` (cut from
`boxfinish/probe-switch-off` at `8f9c3596a89`). Nothing here merges.

## Set-up

- **Timing**: `cargo test --release` (CI's profile not used), one drive at a
  time on an otherwise idle 4-core box, `parallel: false`, so a leaf runs
  on one thread. Leaf times are the median over a drive's leaves; each
  configuration is three drives unless marked, spread given as min–max of
  the three medians.
- **Instrument** (`BOXFINISH_M28=<file>`, `crates/geom-core/src/sym/m16.rs`
  `mod m28`): one `R28` line per first-order read (its own clock, the
  per-leaf memo entries it computed, and — outside the clock — reach,
  longest path, distinct parameters under it); one `L28` line per leaf
  (leaf clock, session graph sizes, the reading's total, op-site counts,
  RSS). `BOXFINISH_M28_LEAN=1` keeps the leaf line and the reading's
  counters only (timing runs). `BOXFINISH_M28_ALL=1` takes the reading at
  every decide (observe only). `BOXFINISH_M28_SEL=1` reads every Select
  whose condition the interval leaves open (observe only).
- **Arms**: `off` (nothing); `onnv` (the reading answering undecided and
  invalid asks: `M17=/dev/null M22_ON=1 M22B_ON=1`); `on` (= `onnv` +
  `M16_VALUES=1`, the arm earlier lanes ran). See "a prototype cost" below
  for why `onnv` is the clean one.
- **Documents** (`crates/editor-core/tests/boxfinish_m28_probe.rs`, built
  through `Recorder`/`DocEdit`/`Node` as a user would):
  - `plate(N)`: a plate with N holes on a pitch-1 grid (√N across), every
    radius the one parameter `r` (0.25 ± 0.05), extruded by the parameter
    `depth` (0.5 ± 0.05). Two parameters. Driven with a 2-leaf budget: the
    root and its halves, all bisecting, so every leaf builds the whole body.
  - `chain(N)`: a 1.5N × 1 plate with a row of N holes, each centre the
    last one's plus the parameter `pitch` (1 ± w), radius `r` (± w),
    extruded 0.5. At w = 0.05 the root leaf fails in both arms
    (`carrier_endpoint_start` invalid, then `dihedral_sign` wide) and is
    meaningless; driven at w = 0.001.
  - `kplate(k)`: 12 holes (4 × 3), hole i's radius the parameter
    `r{i mod k}`, depth 0.5 fixed: k = 1, 3, 6, 12 parameters on one
    document. 32-leaf budget (63 leaves).

## Results (MEASURED unless marked EXTRAPOLATED)

### A prototype cost, first
`BOXFINISH_M16_VALUES=1` (the side table of every minted op's value, a
SipHash map insert per op) costs more than the reading: plate N=16 one
leaf, off 6.25–6.48 s; M17 mode alone 9.3–10.4; + value table 14.3–14.7;
reading without the table (`onnv`) 7.8–8.5; with it (`on`) 12.6–13.0. At
N=64 `on` is 214–230 s a leaf against `onnv` 124–128. Verdicts, reads and
graph sizes are identical between `on` and `onnv` on the plates and on
kplate k=1. A shipped reading carries the value on the node; `onnv` is
the clean arm. (The chain runs below are `on`.)

### Q1 per read
- Time follows the per-leaf memo's MISSES, not reach: ~1.2 µs per newly
  enclosed node at 2 params (log-log slope 0.89 / 1.01 / 1.03 at N=4/16/64);
  a read served wholly by the memo 1–1.9 µs. Per-node cost grows with the
  parameter count: 1.02 / 1.23 / 1.44 / 1.79 µs at 1 / 3 / 6 / 12 params.
- Reach per read: median ~300–700 nodes at every N; tail 15k / 57–64k /
  225–238k (N=4/16/64), depth ≤ 469; every read reaches every parameter.
- The ten most expensive (N=64, 0.30–0.80 s each): all on the extrude's
  cap (node 210), `side_at_infinity_denom` on an INVALID margin and
  `curve_face_pose_disc`; reach 225–238k. The denominators all DECLINE
  (`poison`).
- Sharing: summed reach / distinct nodes reached in a leaf = 24× (N=4),
  4.9× (16), 3.1× (64), 39× (kplate k=1). The prototype's per-leaf memo
  already serves these; without it the reading would cost
  1.0 / 5.8 / 52 s a plate leaf and 23 s on kplate k=1's 3.9 s leaf
  (EXTRAPOLATED: summed reach × 1.2 µs).

### Q2 growth with the document (plate, 2 params)
| N | leaf off s | leaf onnv s | reading s/leaf | reads/leaf | ms/read | nodes/leaf |
|---|---|---|---|---|---|---|
| 4 | 0.74 (0.64–0.76) | 0.82 (0.80–0.90) | 0.11 | 91 | 1.2 | 0.34M |
| 16 | 6.65 (6.09–7.01) | 9.60 (8.96–9.66) | 1.36 | 372 | 3.7 | 1.94M |
| 64 | 105.5 (101–108) | 124.6 (124–128) | 19.3 | 1,473 | 13.1 | 19.3M |

Slopes (16→64): leaf off 1.99, onnv 1.85, reading 1.91, reads 0.99,
nodes 1.65. What grows fastest is one read kind: `side_at_infinity_denom`
on invalid margins: reads ∝ N (8/32/128 a leaf), each read's new nodes
∝ N (6.4k/24k/95k), so N² a leaf: 51 ms / 0.98 s / 18.0 s = 93 % of the
reading at N=64, and none of it answers. Per-hole reads (`props_chart_*`,
`props_face_extent`, `arc_span`) keep a constant reach (80–660) and grow
linearly. Chain (`on`, ±0.001): the reading SAVES time: N=16 7.25 → 2.67 s
(one certified leaf either way), N=64 3 leaves × 114 s bisecting to budget
→ 1 leaf 26 s certified whole; reads 6 / 6 / 1,366 a leaf. History: the
chain's `dihedral_sign` reads at N=64 reach 3.1–3.5k at every one of the
64 holes (depth 196–226): a read's cost follows its own margin (and, on a
face, the face's size), not the history beneath it.

### Q3 growth with parameters (kplate, 12 holes, 63 leaves, 32-leaf budget, 1 drive each)
| k | leaf off s | leaf onnv s | reading s/leaf | reads/leaf | ms/read | certified mass on/off |
|---|---|---|---|---|---|---|
| 1 | 3.92 | 1.32 | 0.20 | 221 | 0.9 | 0.227 / 0 |
| 3 | 3.97 | 4.54 | 0.68 | 622 | 1.1 | 0 / 0 |
| 6 | 4.07 | 5.11 | 0.87 | 486 | 1.8 | 0 / 0 |
| 12 | 3.33 | 5.32 | 1.10 | 268 | 4.1 | 0 / 0 |
Every drive ends at the budget; no k certifies the box whole at ±0.05.

### Q4 memory
Node table 80 B an entry; capacity 0.46M / 3.7M / 29.4M (N=4/16/64);
forms 89k / 328k / 1.28M (+ early 57k / 223k / 886k). RSS off 0.27 / 1.1 /
6.7 GB; onnv 0.29 / 1.33 / 8.76 GB (the reading's memo: 13.0M entries at
N=64, ~155 B each). The session is freed between leaves: RSS is a
high-water mark, flat across 3 (plate) and 63 (kplate) leaves.

### Q5 reads not yet prototyped (per leaf, plate N=4/16/64)
- Arm choice, a Select whose condition the interval leaves open:
  26k / 245k / 3.35M (Select evaluations 51k / 479k / 6.4M). Read from the
  expression (observe only, `BOXFINISH_M28_SEL`): 2.5–3.5 / 1.6–2.0 / 1.3 µs
  each, 0.06–0.09 / 0.37–0.51 / 4.2 s a leaf, decides 6–18 / 2–12 / 4.6 %.
  The leaf is within noise of `onnv` (the conditions' enclosures serve the
  sign reads: 17.2 s against 19.3 s at N=64). kplate k=12: 144k a leaf,
  2.7–3.0 µs each, +0–5 % a leaf.
- Min/Max open on the interval: 98k / 877k / 11.4M; at the Select rate
  0.13 / 1.1 / 15 s a leaf (EXTRAPOLATED).
- Validity (sqrt, inv, asin, acos, atan2 with the argument not inside the
  domain on the interval): 0.2–0.5k / 0.9–3.4k / 38k of 147k / 1.09M /
  13.2M evaluations; bounded by the memo, ≤ 0.05 s + misses (EXTRAPOLATED).
- A reported measure's range: one read per measured scalar; these
  documents have none.
- Every decide read (`ALL`, `on` arm): 6.8k / 23k reads, 0.25 / 1.67 s a leaf.
- By count arm choice dominates (2,300× the sign reads at N=64); by time
  the sign/invalid reads on the cap still do.

### Q6 where it would be prohibitive (EXTRAPOLATED)
- Document size: the reading never doubles a plate leaf at any N: its
  clock is 14–20 % of the off leaf at every N, because it and today's leaf
  share the N² driver. The leaf itself: N^1.85 with the reading, ~450 s at
  N=128, ~1,600 s at N=256 (×2 per ×1.45 in N, ×10 per ×3.5); memory gives
  first: graph N^1.65, ~60M nodes and ~27 GB onnv at N=128.
- Parameters: leaf +14 / +26 / +60 % at k=3/6/12: ×2 at k≈20, ×10 at
  k≈180 on the whole leaf (≈75 and ≈750 on the reading's own clock).
- Read kind: none with the per-leaf memo; WITHOUT it the reading is ×6 a
  leaf on kplate k=1 and +130 % on plate N=4.

Worst case: plate N=64. 93 % of the reading's 19 s a leaf is 128
`side_at_infinity_denom` reads, each enclosing a fresh ~95k-node graph:
the aimed ray's denominator is levered by `selection_reach` (the max over
every face of the body of that face's reach from the ray's origin,
`topo/src/solid_contain.rs`), rebuilt for each ray origin, so each read
walks a graph the size of the body, and the body casts a ray per hole.
The reading then declines every one of them (`poison`).
