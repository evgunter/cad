## For Ev

**What is asked of you.** Approve one state for these walks, rule on three choices inside it, and accept one small class that newly refuses. Both designs now recommend this state. It is built for the torus behind a switch and measured on the crate; it is not built for the cone.

**The state.**

- **Read at a point:** the conic's distance from the surface, in metres. On a torus that is `hypot(ρ − R, z) − r`, with `ρ` the distance from the axis and `z` the height over the equator. Signs, where a root is placed, and clear margins all come from it. Nothing is expanded about a centre.
- **What the walk steps, on a torus:** the torus's polynomial along the conic, formed at each point as the distance times a positive factor: `F = G·(G + 4Rρ)`, with `G = δ(δ + 2r)` and `δ` the distance. Its value and three derivatives come from the distance's by the product rule. The two cannot disagree in sign.
- **Where the bound comes from:** along a circle `F` is a trigonometric polynomial of degree two, along an ellipse of degree four. Sixteen of its point values round the turn determine it exactly, and its amplitudes give one bound on its fourth derivative for the whole turn.
- **Sphere and wall:** the walk steps the distance itself, bounded from the amplitudes of the squared distance. This is as already built.
- **Cone:** the same as the torus, with the cone's degree-two form read as the distance times `ρ cos α + z sin α`. Not built.

**Why not the distance stepped on a torus, which this PR recommended before.** Its bound is made from how fast the carrier moves, and cannot see that the motion cancels when a carrier hugs the surface. A second bound through the polynomial was tried, and it fails near a ring's hole.

**Crate figures.** 2,982 rows: nine torus shapes, spheres and walls, three tolerances; circles and ellipses winding round the tube, along it, in a Villarceau circle's plane, and at a constant stand-off of 1e-7 to 1e-3 m. Every root was checked by position against the exact oracle.

| | main | distance as built | distance, second bound | **the state** |
|---|---|---|---|---|
| rows answered | 1,856 | 1,826 | 1,863 | **1,919** |
| rows main answers, now refused | – | 89 | 52 | **6** |
| rows main refuses, now answered | – | 59 | 59 | **69** |
| one decided answer changed to another | – | 0 | 0 | **0** |
| Villarceau-like rows main answers (102) | 102 | 31 | 66 | **102** |
| constant stand-off rows (102) | 98 | 94 | 96 | **102** |
| whole battery, seconds | 0.129 | 0.354 | not timed | **0.122** |

- Under the state, every root of all 1,919 answers lies within ε of an exact crossing.
- Sphere and wall, 432 rows: main answers 300; as built, 305, with none lost.

**What newly refuses against main** (your standing condition).

1. **Six rows.** A circle winding round the tube of a torus of R 600 m, r 300 m, crossing it twice, at ε = 1e-8. Main certifies two crossings, correctly. The state refuses on the root-slack check. The cause is that check's form, not the walk.
2. **Nothing else on the torus.** No other row main answers is refused.
3. **Sphere and wall:** none.
4. **Cone:** unknown until it is built.
5. **Not new:** 34 rows whose carrier never leaves the band's gap are refused by main and by every state.

**Three choices that are yours.**

**A. The root-slack check still holds a rounding charge.**

- Main with its charge simply deleted certifies misplaced roots on 277 rows, up to 2e-4 m from the true crossing. So "delete the charge" is not a state.
- Under the state all 277 are refused, but by the root-slack check, which still carries a charged residual. Reading roots from the distance did not remove them; the check did.
- These are crossings too shallow to place at `f64`. The planned replacement decides such a crossing first as a near-tangent pose, with the admission floor in the charge's place. It is not built.
- *Land now:* the torus doors land with that one charge still in the tree. The replacement's acceptance test is that these 277 rows still refuse.
- *Wait:* nothing lands until the replacement exists, and main keeps its present charges meanwhile.
- I recommend landing now.

**B. Ellipses against a nearly closed ring.**

- On a ring of R 300 m, r 299.99 m the interpolated bound's rounding is 2 to 11 times the admission floor, on the ellipse door only. Circles there, and everything on R 100 / r 99.9, are inside it.
- Four such rows are answered by the walk, all correctly. Main answers two of the four.
- *Accept:* answers there rest on a bound past the floor. None is wrong on the crate.
- *Refuse:* the ellipse door refuses on rings whose hole is narrower than about R/2,500. That newly refuses 2 rows main answers.
- *Cut finer:* start the walk with more pieces on such rings. The rounding enters as the fourth power of a piece's width, so twice as many pieces brings R 300 / r 299.99 inside the floor. Nothing is charged and nothing refused.
- The threshold and the piece count are scaled from the two measured shapes. Neither *Refuse* nor *Cut finer* is built.
- I recommend *Cut finer*.

**C. The cone.**

- *Follow the torus* (recommended). In a model, a cone's section ellipse shifted in its plane, which crosses twice at a shallow angle, is answered on 32 of 36 rows this way.
- *Step the distance*, as decision 2 recommended. The same model answers 15 of 36.
- Neither is built. The cone's newly refusing class is told to you when it is.

**This PR's four decisions.**

- **Decision 1.**
- Stands: these readers read the distance at the conic's point, in metres.
- Stands: that replaces PR 7523's third decision, "read a rounding bound at the point".
- Changes: on a torus the walk steps the polynomial formed from that distance, bounded by its interpolated amplitudes.
- The bullet "Rejected: the surface's own polynomial" goes.
- Rejected now: the distance stepped on a torus, with either bound, and main with its charge deleted.
- **Decision 2** is choice C.
- **Decision 3** is the list of what newly refuses, above. The earlier counts (3 of 38, then 81) are superseded.
- **Decision 4, the README sentence,** changes. As drafted it lets an expansion about a centre supply the amplitudes a bound is built from, and on the crate that reading certified misplaced roots. It should say:
- what a reader reads at a conic's point is its distance from the surface;
- a bound over a cell is built from the amplitudes of a simple form (a squared distance, a height), or of the surface's polynomial interpolated from values read at points;
- no expansion gives a decided value.

## For the orchestrator

**My round-7 conditions against the crate.**

- **Hold 1, the Villarceau rows answered, nearly closed included: held.** By the row files there are 71 such rows among those the built walk loses, not 73, and the state answers all 71. Over the family, 102 of the 102 main answers.
- **Hold 2, no decided-to-different, oracle holding: held by position.** All 1,919 answers are placed. The "oracle row" does not test this state's bound; it checks the distance bound.
- **Hold 3, no base answers lost beyond the six root-slack rows: held exactly.** The six are `near t300 wind1 ±s` at 1e-8.
- **Drop 1, "the charge-deleted polynomial walk certifies a wrong answer": triggered, but mis-aimed.**
- I named the fallback run as the test of my state. It is not my state: it expands about the centre and reads roots off the polynomial.
- What its failure means: the amplitudes must be interpolated, and my round-7 softening ("the existing harmonics can stay") is withdrawn.
- The addendum adds that the state avoids those 277 only through the charged meter. That is choice A, and a real limit of the state as built.
- **Drop 2, the quotient route answers the R 300 / r 299.99 rows: not triggered.** It leaves 52 of main's answers refused. The attribution is the cofactor's derivatives through `ρ` near the axis.
- **Drop 3, Ev lets nearly closed rings refuse: still Ev's.** It is now choice B.
- **The side rows.**
- Constant stand-off: 102 of 102 under the state. The built walk gets 94, so my "easy case" held except at 1e-6 off the nearly closed rings.
- The 55 gains: 49 kept, by the lane's count. All six lost are rows main refuses.
- **Rounding.** The crate's 33 to 180 on ellipses and at most 7.8 on circles sit inside the ranges I derived last round (6 to 360 and 0.3 to 17). My earlier 1e5 to 6e6 was before the piece-width factor, and with ellipse weights.

**What moved me.**

- The addendum: root placement is not made sound by the walk's state alone. I had not seen that.
- The fallback's 277 rows: interpolation is necessary, not a preference.
- **Nothing in the other report's round 7 is left unanswered.**
- It holds the same state.
- Its spindle and horn caveat is moot: the kernel mints ring tori only.
- We agree to leave the cover rule out.

**What I checked myself.** I copied the lane's `v2_base`, `v2_head`, `v2_r1`, `v2_r2` and `v2_truth` row files from `FETCH_HEAD` caffdeaf1 into a scratch directory of my own and recounted. Every figure in the table is my recount and agrees with the lane's wherever the lane gave one.

- On this battery the built walk loses 89, not 81: 71 Villarceau-like, 10 winding, 8 constant stand-off. The battery has 102 more rows than the first.
- R 300 / r 299.99 ellipse rows: 36. Main answers 18, of which 16 are `Apart` at the pose and 2 are walk answers. The state answers 20.
- Torus ellipse rows: 306. Main 206, the state 209, none lost.
- I did not recompute positions against the oracle. "Placed", and the addendum's figures, are the lane's.

**From where.**

- **Crate:** everything in the table; the 277; the rounding figures; the two named bodies.
- **Model (mine, round 6):** the cone's 32 and 15 of 36.
- **Derived, unbuilt:** choice B's threshold of R/2,500 and the finer cut. The linear scaling in the closure ratio `(R + r)/(R − r)` comes from two shapes only (2,000 gives at most 2.1; 60,000 gives 33 to 180). It needs a third shape before it is written into code.
- **Unbuilt:** the cone under any state; the uncharged root-slack replacement; either remedy for choice B.

**Risks I would flag.**

- **The meter's form is fragile.** A first form lost 90 rows. The six lost rows are that check being stricter than main's on one torus, and may come back with the replacement.
- **Most refusals are the meter's.** 735 of the state's refusals on the torus circle door are root-slack refusals. The replacement will move many rows either way and deserves its own battery by position.
- **No interval lane was run.**

**Housekeeping.** My scratch directory `~/.local/share/cad-work/designer-conic-r8-n3w7q2` is removed. The fetch wrote `FETCH_HEAD` only, and `/home/user/cad` has an empty `git status`. I built nothing, read no `analysis/*` branch (only the `analysis/` path on the lane's branch, as you allowed), and read no `designer-*` directory other than the one named.
