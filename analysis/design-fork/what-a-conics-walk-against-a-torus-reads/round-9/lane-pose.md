# The lane's attributions (22:49Z) and its near-tangent pose run (22:55Z), 2026-12-11

The implementing lane's claims, as sent; every figure by root position against the exact oracle. Battery v2: 2,982 rows. "Base" is main; "head" is the distance walk as built on the unit branch; "remedy two" is the agreed state (the polynomial stepped, interpolated amplitudes, signs and roots on the distance).

## Attributions (probe `74c05f8fc`; rows `round6/v2_r2nocharge.tsv`, `round_all.tsv`)

1. **Correction.** On battery v2 the rows base answers and head refuses are 81 = 71 Villarceau-like + 10 winding (the earlier "73" was the first battery against an earlier build). Remedy two answers all 71 Villarceau-like rows, placed. Its 6 refusals among the 81 are all winding (R 600 / r 300, one turn, ε 1e-8, s = ±1e-7, ±1e-6, ±1e-5). The other 4 winding rows of the 81 it answers, placed.

2. **What the root slack reads** (`RootSlack`: reach = ceiling·(|reading| + its running bound), over the walked function's least slope near the root, times the top speed, decided against the band):
   - base: circle door `conic_torus_implicit` (F factored, `((ρ−R)² + h² − r²)((ρ+R)² + h² − r²)`, with a running bound), ceiling 1, lever F's slope; ellipse door `conic_torus_residual` (`(d² + h² − r²)/2r`, with a running bound), ceiling the smaller of the carrier's and surface's |F|/|res|, lever F's slope.
   - head: both doors `conic_torus_residual` with its running bound, ceiling 2r/(r + √(r(r − 2Kε))) (about 1; 2 on a tube under 2Kε), lever δ's slope.
   - remedy two: `conic_torus_residual` times 2r·Q(θ), Q = (ρ+R)² + z² − r² at the point, value and bound scaled alike, ceiling 1, lever F's slope.

   With the bound zeroed (remedy two otherwise as built):
   - the 6 R 600 / r 300 rows: all 6 answer, all placed within ε. They refuse BECAUSE of the charge.
   - the 170 Villarceau-family Meter rows (base refuses all 170 too): 48 would answer, of which 15 are placed within ε, 10 are off by more than ε but within Kε, and 23 are off by MORE than Kε; 122 still refuse (the value at the root over the slope alone is past the band).
   - whole battery with no charge: 180 rows hold a root more than Kε off (e.g. R 600 / r 300 along the tube at s −1e-5, ε 1e-8: roots ±1.58746376517 against true ±1.58746376512). So the charge is load-bearing for the meter as a class; on these 6 it is not.

3. **The 6 gains lost** (rows head answers that remedy two refuses), all winding at s = +1e-7 at ε 1e-8 (the stand-off is Kε exactly), each a certified miss on head. Head clears the pieces in metres off δ's own jet at about Kε + 0; remedy two clears them on least|F| over a per-cell ceiling of the cofactor read at the cell's far corner, which is above the cofactor's value on the cell, so the margin in metres falls below Kε into the gap. Binding quantity: the cofactor ceiling's excess over the cofactor, against a stand-off sitting on Kε.

4. **Past the 16 u·size floor**: all 12 R 300 / r 299.99 winding-ellipse sums (33 to 180 u·1000 m); no circle sum on either nearly closed ring passes it. Remedy two ANSWERS by the walk on such a sum 4 rows, all at ε 1e-8: s = −1e-7 near and far (a miss of the arc, true; base refuses Tangency) and s = +1e-5 near and far (two crossings, placed; base answers the same). If a cell whose sum's rounding passes the floor refused instead: against base, answered → refused 2; against remedy two as built, answered → refused 4.

## The near-tangent pose under remedy two (probe `98294ad81`; rows `round6/v2_r2pose.tsv`)

**The form built.** At each root the walk is about to place, before its slack, the pose decides the crossing's sine, |δ′(root)| / |C′(root)| (δ′ off the distance's jet at the point), against the lever's ratio to the run's rounding reach: margin `R_reach·sin − L`, decided positive as an enclosure's sign, with L = |C(root)| + |torus centre| + R (the coordinates' distance from the world origin plus the major radius: the size a short chain on them rounds at). Not positive: the root refuses `Unsettled::Tangency`. Positive: the slack reads F at the point with NO bound (value over the walk's least slope, ceiling 1). On this probe the reach is `tolerance::rounding_reach(band.zero(), band.k())` off the band, not yet handed down through the one `Tolerance` door (plumbing; nothing else differs).

1. **No root off a true crossing**: 1,821 answers, every root within ε of an exact crossing. The 277 rows the charge-deleted walk misplaced: all 277 refused (Tangency). One body: torus R 100, r 0.01 at the origin; circle along the tube, centre (0, 0, 0.01 − 1e-5), normal (1e-6, 0, 1), radius 100, arc (−3, 3), ε 1e-8: base two crossings placed, pose Tangency.
2. **Against base**: answered → refused 127, refused → answered 92, decided → different 0. The 127 by family (all Tangency): along the tube 76 (thin 28, thin300 24, t4 8, t1 8, t300 6, fat 2), Villarceau-like 42 (closed100 30, thin 6, t4 2, t1 2, fat 2), winding 9 (t1 3, t4 4, thin 2). The six R 600 / r 300 winding rows at 1e-8: all six ANSWERED, placed.
3. **Against remedy two with its charged residual**: gains 30 (winding 18, the six R 600 / r 300 among them; winding ellipses 12), losses 128 (along 76, Villarceau-like 42, winding 10), all Tangency. The 170 root-slack Meter rows of the Villarceau family: all 170 refused Tangency. The 71 Villarceau-like rows head lost: 54 answered under the pose (all placed), 17 now Tangency; the 55 head gains: 48 kept.
4. **The form, and what the first one taught** (the lane's words, shortened):
   - Read where the quantity is used: a whole-carrier ceiling for the meter lost 90 rows; read at the root it lost none. The pose reads its sine and lever at the root for the same reason.
   - The arm must be the coordinates' size, not the local offset: with L = |C(root) − centre| + R, 5 roots on the far placement (centre (−150, 80, 40)) land past ε (within Kε): the point's rounding is at its world coordinates.
   - With L at world scale the pose is conservative: it refuses every shallow crossing whose sine is under L/R_reach (about 1e-5 at ε 1e-8 for a 200 m lever), including 116 rows base answered and placed. "The cost of nothing charged; the charge it replaces bounded the actual chain (u·|C|·few), the pose bounds the admission rule's (16 u per box metre, over K − 1 headroom)."

Cost: battery 0.120 s (base 0.129).

## Summary table (answers out of 2,982; against base)

| state | answered | base answers, now refused | base refuses, now answered | misplaced roots |
|---|---|---|---|---|
| base (main) | 1,856 | – | – | 0 |
| remedy two, root slack charged | 1,919 | 6 | 69 | 0 |
| remedy two, charge zeroed, no pose | not given | 0 of the six | not given | 180 rows |
| remedy two, pose, slack uncharged | 1,821 | 127 | 92 | 0 |

## Text in force (for reference; `crates/geom-core/README.md`, "Float rounding", on the branch of `[ev]` PR 8299, whose principle Ev affirmed on 2026-12-05)

> A rounding bound is not a value a site holds: at `f64` nothing reads, combines or decides one. What must account for rounding is evaluated at `Interval`, whose enclosure is the bound.

Pending from the lane, not yet in: the ellipse door on nearly closed rings under (i) the 16 point values read in double-double and (ii) twice the starting pieces, on two further nearly closed shapes.
