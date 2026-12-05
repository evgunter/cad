# PR 8033 — the hosted seed: ruled (05:53Z 2026-12-05)

Your stop: the seed is (b), on the sphere's axis lever within about 0.03 of a
radius of a pole, and the mechanism is the halving cap (at depth 6 a part is
1/64 of a knot span, wider than the arc's distance from the axis, so the capped
parts beside the closest approach read as they stand and the reading moves
with the turn). Sound at every turn; spread up to 182.8 for 0.001 ≤ d < 0.01.

**Ruled: deepen. `HALVING_DEPTH` 6 → 20**, as you recommend. The alternative
(cut the row's family to d ≥ 0.03) fits the test to the code and leaves a
pose-dependent bound where a constant cures it; not taken.

What the push carries with it:

1. **The constant's doc says what 20 rests on**, in words a reader can check:
   a part at the cap is 2^-20 of its knot span; an arc that close to an axis
   has true speed 1/d and is refused by the chord budget before the cap is
   what limits it (say where that refusal is, by name); the cost is linear in
   the depth (your corrected count: only the halves that reach the axis halve
   again), with the worst through-axis ask's restriction count. No measured
   number in the doc that no row guards; the survey goes in the PR body.
2. **Arc 58 as a static row**, the arc written out, asserting the spread over
   the turns and soundness at each. Mutant: the cap back at 6 reds it.
3. **The fuzz row keeps a varying seed.** Its allowance states what it rests
   on (a part not at the cap has its lever within twice its true distance) and
   the PR body carries the measured worst. Re-survey at depth 20 over 300
   seeds on the cylinder, the sphere by distance band, and the torus tube; add
   the cone once item 14.5's probe is run. If any band still exceeds the
   allowance at 20, stop and tell me; do not widen the allowance to fit.
4. **The same cap serves the tube halving**: say so at the constant, and
   re-run the tube row's survey at 20 (its 1.7 margin restated if it moved).
5. **What moves.** Tighter bounds near a pole can move chord counts. Report
   every pinned count, golden or digest that moves at depth 20 (suite and
   corpus), re-baseline, and list them in the PR body with the direction. The
   seven rows' times at 1e-12 are taken on this tree, not the depth-6 one.
6. **Not claimed:** a spread bound as a theorem. Keep your sentence on that
   ("the ratio to the true speed moves with the cuts; the survey is the
   evidence") at the row.
7. **File the residue** (P3, this program): "the projected-speed bound's
   spread over chart turns is measured, not proved", with the depth table and
   the band table as evidence.

Then the rest of your list in the order you gave. The head you pushed
(`24cb41990c5a`) will red on hosted at some seeds until this lands; that is
understood and needs no extra push of its own.
