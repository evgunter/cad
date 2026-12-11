## For Ev

**Decision.** On a torus, the walk steps the torus's own polynomial, built at each point from the distance. Values, signs, roots and margins are read from the distance at the point, in metres, and nothing is charged.
- The bound over a cell comes from that polynomial's amplitudes, interpolated from its values at 16 points round the turn.
- A crossing too shallow to place is decided as a near-tangent pose, not by a charged residual.
- Sphere and wall stay on the distance as built.
- The cone follows the torus, but lands later, with its own measurements.

**Terms.**
- A *walk* certifies where a circle or ellipse meets a surface. It cuts the curve's parameter into cells. On each cell it bounds a function that vanishes on the surface, using the function's value and three derivatives at the cell's middle plus a bound on its fourth derivative over the cell.
- The *distance* is the curve's signed distance from the surface, in metres. On a torus it is `δ = hypot(ρ − R, z) − r`, with `ρ` the distance from the axis and `z` the height over the equator.
- The *torus polynomial* is `F = G·(G + 4Rρ)`, with `G = δ(δ + 2r)`. It equals the distance times a cofactor that is positive on every torus the kernel holds (it holds only ring tori), so `F` and `δ` always share a sign.

**The final state.**
- **What the walk steps on a torus:** `F`. Its jet at a cell's middle comes, by the product rule, from the jets of the distance and of `ρ` at that point.
- **What is read at a point:** the distance. Signs, bisection, root placing and clear margins all come from it. A margin is `|F|` divided by a ceiling on the cofactor across the cell.
- **Where the bound comes from:** `Σ k⁴·|Aₖ|`, where the `Aₖ` are `F`'s harmonics round the turn, interpolated from `F`'s values at 16 points. Nothing is expanded about the curve's centre. Along a curve that hugs the surface every amplitude is about as small as the stand-off, so the bound sees what the curve does.
- **A crossing too shallow to place:** decided as a near-tangent pose. Its band reaches as far as the run's rounding reach, read through the one tolerance door. This replaces the root step's charged residual. **It is not yet built**, and it carries weight (see "What still has to be shown").
- **Sphere and wall:** the distance, as built. Their bound already comes from the amplitudes of the squared distance from the centre or axis, and the crate shows no loss there.

**Measured on the crate.** The run covers 2,982 carriers against main, 102 of them standing a constant distance off a torus. Every root was checked by *position* against the crate's exact oracle. In the run, the root step still carries its charged residual.

| against main | the distance as built | **this state** | the distance with a quotient bound |
|---|---|---|---|
| main answers, now refused | 81 | **6** | 52 |
| main refuses, now answered | 55 | **69** | 59 |
| a decided answer that changes | 0 | **0** | 0 |
| roots off a true crossing | 0 | **0** (1,919 answers) | 0 |
| constant stand-off: certified misses | 94 of 102 | **102 of 102** (main 98) | 96 of 102 |
| whole battery | 0.35 s | **0.12 s** (main 0.13 s) | not given |

- **Main reading its centre expansion with the charge simply deleted** certifies a root far from any true crossing on 277 carriers, up to 2e-4 m along the arc. Main refuses those carriers today, and so does this state. That is why the amplitudes are interpolated rather than taken from that expansion.
- Reading roots from the distance alone does not remove those misplaced roots. The root step's charged residual refuses them.
- **The quotient route** steps the distance and bounds it through `F`. It needs the cofactor's derivatives, which grow without limit as a carrier passes the hole of a nearly closed ring.

**What newly refuses against main (your standing condition).**
- **One class, 6 carriers:** circles winding round the tube of a fat ring (R 600, r 300) at a stand-off near the band, at tolerance 1e-8. They refuse in the root step, not in the bound. The distance as built refuses them too.
- The 73 carriers lying along a Villarceau circle that the distance walk lost are answered again, every root placed.
- Carriers that never leave the band's gap (a stand-off of 1e-7 at tolerance 1e-8) refuse under main and under every state. Refusing them is the right answer.
- **This list is not final.** The root step's replacement is unbuilt. Whatever it newly refuses comes to you before this lands.

**What makes the hugging carriers.**
- A circular edge placed along a Villarceau circle, booleaned against the torus.
- A torus face bounded by a Villarceau arc (sweep mints these), booleaned against a second torus close to it.
- Offsetting or shelling such a face gives an edge at a constant stand-off. Every such carrier is a certified miss under this state.
- A bitangent plane cut does not make one: that section is marched, not minted as a circle.

**What still has to be shown before this lands.** The near-tangent pose has to replace the charged residual, and then the run has to show three things:
- no root off a true crossing, the 277 carriers included: each either refused or placed;
- no carrier main answers newly refused beyond the class above, unless it is brought to you;
- the 6 R 600 / r 300 carriers either answered or explained.

An earlier form of that step lost 90 carriers, so the form matters.

**Your choices.**
1. **Ellipses on a nearly closed ring.** On R 300 / r 299.99 (a 1 cm hole), the interpolated sum's rounding on the ellipse reader is 2× to 11× the admission floor. Circles stay under the floor on every ring: 7.8 at most against 16.
 - On that ring the walk answered 4 ellipse carriers on such a sum, all correct.
 - One example: an ellipse with semi-axes 299.99 + 1e-5 and 0.8·299.99, two crossings, placed, at 8× the floor. The same ellipse at + 1e-6 is refused at 11× the floor.
 - **(a) Read the 16 point values in double-double** on the torus readers (unbuilt). The crate's oracle already measures in that arithmetic. The rounding then falls far below the floor, and no answer changes. The cost is 16 slower evaluations per reader call. **Recommended.**
 - **(b) Refuse the ellipse reader on such rings**, by a gate stated in the stored radii. It is cheaper. It refuses ellipses on rings with tiny holes: on R 300 / r 299.99, 20 winding-ellipse carriers are answered today under this state.
 - Leaving it as built is not on offer: it answers on a bound past the floor.
2. **The cone.** No state is built for the cone; every figure here is modelled.
 - **(a) Follow the torus.** Step the cone's quadratic form, read as the distance times `ρ cos α + z sin α`, with interpolated amplitudes. Modelled: an ellipse shifted within its own section plane is answered on 30 to 32 of 36 carriers. **Recommended.**
 - **(b) Keep the distance.** Modelled: 15 of 36.
 - Either way the cone lands with its own run against main, and any class it newly refuses comes to you then.

**What happens to PR 9001's decisions.**
1. **Decision 1.**
 - Stands: readers read the distance at the point, in metres, with nothing charged.
 - Stands: the replacement for PR 7523's third decision.
 - Changes: on a torus the walk steps `F`, built from the distance at the point, and the bound is `F`'s interpolated amplitudes. The order stays. A shallow crossing is decided as a near-tangent pose.
 - Its "Rejected: the surface's own polynomial" bullet is replaced by two rejections: the polynomial read off the centre expansion with the charge deleted (277 roots misplaced), and the distance with a quotient bound (52 refused). The lower-order rejection stands.
2. **Decision 2.** It is no longer a trade between cells and one function. The cone follows decision 1, under choice 2.
3. **Decision 3** is restated from the crate:
 - main is right on all 81 carriers the built walk lost;
 - under this state 6 carriers newly refuse, the class above, pending the root step;
 - the bodies that make the hugging carriers are those listed above.
4. **Decision 4 (the sentence).**
 - First half: "what a reader reads at a point is the distance; on a torus it steps the surface's polynomial formed from that distance at the point".
 - Second half stands: an expansion about a centre never gives a decided value.
 - Add: amplitudes come from values at points round the turn.

## For the orchestrator

**My round-7 conditions, one by one** (the crate at `caffdeaf1`, the lane's figures).
1. **Binding term behind the 44 the switched route left: held.** It is `D`'s derivatives through `ρ` near the axis. The quotient routes are dropped.
2. **`F` stepped with interpolated amplitudes, on all carriers: held, apart from one part.**
 - Held: the Villarceau-like carriers are answered, decided-to-different is 0, every root is placed, and the cost equals main's.
 - Not held: 6 of the 55 gains are lost (winding at 1e-7, tolerance 1e-8). Main refuses those, so they are a cost against the distance as built, not a regression.
3. **Rounding: held on circles, not on ellipses** on R 300 / r 299.99 (33 to 180 against 16). 4 walk answers sit on a sum past the floor, all correct. I had asked that such carriers refuse instead. Hence choice 1.
4. **Constant stand-off: held** (102 of 102).
5. **Drop conditions: none met.** The only losses against the distance as built are the 6 winding carriers above. The circle reader stays under the floor. The nearly closed rings lose nothing against main.

**What the addendum moved.**
- I had read "every root placed" as a property of reading roots from the distance. It is not. The 277 misplaced roots are kept out by the root step's charged residual: a rounding bound held at `f64`, which is what this unit removes.
- So the near-tangent pose that replaces it is now the piece that decides soundness, not tidying. I put it into the final state and into "What still has to be shown".
- Test for it: all 277 refused or placed; 0 off a true crossing; newly refused against main only the class above, or brought to Ev.

**Open questions for the lane.**
- "71 of 73 Villarceau answered" against "75 of 81 answered, the 6 refused all R 600 winding" (81 = 73 + 8 winding). Which 2 Villarceau carriers refuse, and does main answer them? If it does, they join decision 3's class.
- The ellipse × torus door's newly refused count against main, on its own.
- The near-tangent pose: built and run over the 2,982 carriers, its rounding reach read through the one tolerance door.

**The other report's round 7.**
- It leaves nothing of mine unanswered. Its state A is this state.
- The crate supersedes three of its points:
- its "main stepping the polynomial answers all 81" was read with the charge in place;
- its view that the existing harmonics might stay is ruled out by the 277 misplaced roots;
- its derived rounding ranges for nearly closed rings are replaced by the crate's figures.
- Both reports drop the cover rule.

**What is from where.**
- From the crate: every number in the table, the classes, the bodies, the rounding, the attribution, the 277.
- Modelled: the cone (the other report's round-6 model).
- Unbuilt: the near-tangent pose replacing the charged root step; the double-double read or the gate; the cone under any state.
- I ran nothing this round and made no scratch directory. `/home/user/cad` is untouched.
