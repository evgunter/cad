M28 FINAL (probe lane; boxfinish/probe-read-cost @ 062c79b44d, full text probe/M28-REPORT.md). --release, idle 4-core box, parallel:false, leaf = median over a drive's leaves, 3 drives (min–max) unless marked. MEASURED unless marked EXTRAPOLATED.

Documents (public API, tests/boxfinish_m28_probe.rs): plate(N) = N holes on a pitch-1 grid, all radii one param r 0.25±0.05, extruded by param depth 0.5±0.05 (2 params; 2-leaf budget, every leaf bisects so builds the whole body); chain(N) = row of N holes, centre_i = centre_{i-1} + pitch (±0.001; at ±0.05 the root fails in both arms and is meaningless); kplate(k) = 12 holes, radius of hole i = r{i mod k}, k = 1/3/6/12 params, 32-leaf budget (63 leaves).

CORRECTION TO THE INTERIM, first: the +94 s "on" overhead at N=64 is the probe's value side table (BOXFINISH_M16_VALUES: a SipHash insert per minted op), not the reading. N=16 one leaf: off 6.3 s, M17 mode alone 9.3–10.4, +value table 14.3–14.7; the reading without the table ("onnv") 7.8–8.5, with it 12.6–13.0. N=64: 214–230 s with the table, 124–128 without. Same verdicts, reads and graph sizes in both. A shipped reading carries the value on the node, so onnv is the clean arm; any earlier leaf-cost figure taken with M16_VALUES set carries this table.

Q1 per read
- Time follows the per-leaf memo's MISSES, not reach: ~1.2 µs per newly enclosed node (log-log slope 0.89/1.01/1.03 at N=4/16/64); a read served by the memo 1–1.9 µs. Per node 1.02/1.23/1.44/1.79 µs at 1/3/6/12 params (~1.0 + 0.066·p).
- Reach: median 300–700 at every N; tail 15k/60k/230k (N=4/16/64), depth ≤ 469; every read reaches every parameter.
- Top ten (N=64, 0.30–0.80 s each): all on the extrude's cap, side_at_infinity_denom on an INVALID margin (all DECLINE, "poison") and curve_face_pose_disc; reach 225–238k.
- Repeated sub-graphs: summed reach / distinct nodes in a leaf = 24× (N=4), 4.9× (16), 3.1× (64), 39× (kplate k=1). The prototype's per-leaf memo already shares them. Without it: 1.0/5.8/52 s a plate leaf, 23 s on kplate k=1's 3.9 s leaf (EXTRAPOLATED: summed reach × 1.2 µs).

Q2 growth with the document (plate)
N=4: leaf off 0.74 (0.64–0.76) / onnv 0.82 (0.80–0.90) s; reading 0.11 s; 91 reads; 1.2 ms/read; 0.34M nodes
N=16: 6.65 (6.09–7.01) / 9.60 (8.96–9.66); 1.36 s; 372; 3.7 ms; 1.94M
N=64: 105.5 (101–108) / 124.6 (124–128); 19.3 s; 1,473; 13.1 ms; 19.3M
Slopes 16→64: leaf off 1.99, onnv 1.85, reading 1.91, reads 0.99, nodes 1.65. Quadratic, and today's leaf is quadratic without the reading.
Fastest-growing part: side_at_infinity_denom on invalid margins: reads ∝ N (8/32/128 a leaf) × new nodes per read ∝ N (6.4k/24k/95k) → 51 ms / 0.98 s / 18.0 s a leaf: 93 % of the reading at N=64, answering nothing. Per-hole reads (props_chart_*, props_face_extent, arc_span) keep a constant reach (80–660), linear.
Chain (with the value table): the reading SAVES time: N=16 7.25 → 2.67 s (one certified leaf either way); N=64 off bisects to budget at 114 s a leaf, on certifies whole in one 26 s leaf. History: the chain's dihedral_sign reads at N=64 reach 3.1–3.5k at every one of 64 holes: a read's cost follows its own margin (on a face, the face's size), not the history.

Q3 parameters (kplate, 1 drive each, 63 leaves): k=1/3/6/12 → leaf off 3.92/3.97/4.07/3.33 s, onnv 1.32/4.54/5.11/5.32; reading 0.20/0.68/0.87/1.10 s a leaf; ms/read 0.9/1.1/1.8/4.1. Every drive ends at the 32-leaf budget; certified mass 0.227 at k=1 with the reading, 0 elsewhere and 0 for every k off.

Q4 memory: node table 80 B/entry, capacity 0.46M/3.7M/29.4M (N=4/16/64); forms 89k/328k/1.28M. RSS off 0.27/1.1/6.7 GB, onnv 0.29/1.33/8.76 GB (reading memo 13.0M entries at N=64, ~155 B each). Freed between leaves: RSS is a flat high-water mark across 3 and 63 leaves.

Q5 reads not yet prototyped (a leaf, plate N=4/16/64)
- ARM CHOICE (a Select whose condition the interval leaves open): 26k/245k/3.35M. Read from the expression, observe only (BOXFINISH_M28_SEL): 2.5–3.5/1.6–2.0/1.3 µs each = 0.06–0.09/0.37–0.51/4.2 s a leaf; it decides 6–18/2–12/4.6 % of them. Leaf time within noise of onnv: the conditions' enclosures go into the shared memo and the sign reads get cheaper (17.2 vs 19.3 s at N=64). kplate k=12: 144k, 2.7–3.0 µs, +0–5 %.
- Min/Max open on the interval: 98k/877k/11.4M; at the Select rate 0.13/1.1/15 s a leaf (EXTRAPOLATED).
- Validity (sqrt/inv/asin/acos/atan2 argument not inside the domain on the interval): 0.2–0.5k/0.9–3.4k/38k of 147k/1.09M/13.2M evaluations; ≤ 0.05 s + misses (EXTRAPOLATED).
- Reported measure: one read per measured scalar; these documents have none.
- Every decide (ALL mode, with the value table): 6.8k/23k reads, 0.25/1.67 s a leaf at N=4/16.
- By count, arm choice dominates (2,300× the sign reads at N=64). By time, the sign and invalid reads on the cap still dominate.

Q6 where it would be prohibitive (EXTRAPOLATED)
- Document size: the reading never doubles a plate leaf at any N. Its clock is 14–20 % of the off leaf at every N, because it shares today's N² driver. The leaf itself goes as N^1.85: ~450 s at N=128 and ~1,600 s at N=256 (×2 per ×1.45 in N, ×10 per ×3.5). Memory goes first: the graph grows as N^1.65, so ~60M nodes and ~27 GB onnv at N=128.
- Parameters: leaf +14/+26/+60 % at k=3/6/12 → ×2 at k≈20, ×10 at k≈180 on the whole leaf (≈75 and ≈750 on the reading's own clock).
- Read kind: none is prohibitive with the per-leaf memo. Without the memo the reading costs ×6 a leaf on kplate k=1 and +130 % on plate N=4: a reading that does not share enclosures across a leaf's reads is the prohibitive variant.
- Worst case (plate N=64): 93 % of the reading's 19 s a leaf is 128 side_at_infinity_denom reads, each enclosing a fresh ~95k-node graph. The aimed ray's denominator is levered by selection_reach (topo/src/solid_contain.rs: the max over every face of the body of that face's reach from the ray's origin), which is rebuilt for every ray origin, so each read walks a graph the size of the body, and the body casts a ray per hole. The reading then declines every one of them (poison).

Reds not mine: none met. Nothing running; everything pushed.
