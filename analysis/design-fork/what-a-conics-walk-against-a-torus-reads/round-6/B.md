## For Ev

**What happened.** The distance walk both reports recommended was built, and on the crate it refuses 81 rows main answers. I told you it "keeps what main answers today"; that was wrong.

- My prototype had no rule that every cut must read a definite sign. I listed that as a limit and did not see what it hid.
- **Everything below is from a model of the crate's walk, not from the crate.** I queued a probe on main, and the one build slot was held by another lane for the whole time.

**1. The cause.** The lane's reading is right.

- **It is not the distance as a function.** Along these circles the distance is `s·cos(θ − θ₀)` to first order: amplitude `s`, slope `s` per radian. I sampled it at 40,000 points on all 54 carriers.
- **It is not how the lane built it.** Its fourth-derivative bound is the one we agreed, about `18·r`; mine was `23·r`. The true fourth derivative is about `s`.
- **It is the kind of bound, meeting a rule of the walk.** A bound built from how fast the conic's image moves cannot see that circling the core cancels in the distance.
- Near a crossing of slope `s`, the stretch where the sign is undecided is `2Kε/s` wide.
- A piece is shown monotone only if it is narrower than about `(6s/M)^(1/3)`, with `M` the bound.
- When the first is wider than the second, no cut can be placed and the walk refuses as a touch.
- For `r = 0.25` and `Kε = 1e-7` that puts the limit near `s = 5e-6`. The model agrees: `s = 1e-5` is refused at ε = 1e-8 and answered at 1e-9.

**2. Are main's answers right, and who makes such a carrier?**

- **Right.** Every one of the 54 carriers crosses the torus exactly twice. Main's two crossings on the named body are correct.
- **One exception:** `s = 1e-7` at ε = 1e-8 with K = 10. The carrier never leaves the band's gap, so refusing is the right answer under any design. That is 18 of my 162 rows.
- **The body.** A circle in the plane of a Villarceau circle, concentric with it, with a radius off by `s`.
- It needs a second face that meets that plane in such a circle: a sphere about the Villarceau circle's centre, or a round hole in a plate lying in that plane.
- I know no modelling verb that makes one by accident. It is a deliberate near-coincidence, and rare.
- **The class is wider than Villarceau.** It is any conic that stays within `s` of the surface all round and crosses it at slope about `s`. Two more members, in the model:
- a circle round the tube centred a hair off the core: the walk as built answers 8 of 30;
- a cone's own section ellipse shifted in its plane: 15 of 36.

**3. What I now recommend** (likely, not sure: it is unbuilt).

The readers keep reading the distance at the point. What changes is where the bound over a cell comes from.

- **Torus and cone:** the walk steps the surface's polynomial along the conic, read at each point as *the distance times its positive cofactor*. Its fourth derivative is bounded once, by the polynomial's own amplitudes round the turn.
- **Those amplitudes are interpolated from point values** (16 on the turn). They are never expanded about a centre, so nothing cancels and nothing is charged.
- **Sphere and wall:** as the lane built them. They show no loss, and their distance depends on one squared length.

Three final states on the Villarceau rows (162 rows: 9 torus shapes, 6 stand-offs, 3 tolerances; 144 decidable):

| state | answers | pieces | what it costs |
|---|---|---|---|
| the distance as built | 58 of 144 | 68 to 2,666 | the refusals: 81 rows on the crate |
| the distance, with a run of same-slope pieces read as one monotone piece | 114 of 144 | 68 to 3,590 | a new rule in the shared walk; 30 rows still run out, on a 600 m ring and nearly closed rings |
| the polynomial's own amplitudes, interpolated | 144 of 144 | 16 to 34 | a second quantity on the torus and cone; a ring torus only; rounding past the floor on nearly closed rings |

- No state returned a wrong count on any row.
- On the other classes I ran (150 rows: winding, along the tube, steep crossings) the three differ only on the shallow winding crossings: 8, 24 and 25 of 30.

**Why the polynomial, after I left it twice.**

- Each bound from rates has had a hugging class beyond its reach: second order (winding), third (large tubes), fourth (these crossings). The polynomial's amplitudes have none, because a conic against these surfaces *is* a polynomial of known degree.
- The two reasons we left it are answered by this reading.
- "Two functions kept in step": it is the distance multiplied by a positive factor at the same point, so the two cannot disagree in sign.
- "Its amplitudes cancel": interpolated from point values they do not. I measured the amplitude sum low by at most 7e-5 of itself, and by 1e-5 or less off the nearly closed rings.

**4. What to ask on PR 9001.**

- **Decision 1 stands in part.** Values, signs, roots and margins are read from the distance at the point, in metres, with nothing charged. What changes is the bound. The choice is the three rows of the table above.
- **Its "Rejected: the surface's own polynomial" bullet no longer holds as written.** It rejects a different reading (the two-factor bound), on prototype counts that lacked the walk's cut rule.
- **Decision 2 (the cone) is no longer a separate trade.** The same class appears on the cone, so the cone follows decision 1.
- **Decision 3 should state the class as in section 2**, and say that carriers which never leave the band's gap are refused under every design.
- **Decision 4, second half, stands:** an expansion about a centre gives amplitudes, never a decided value. The first half would become "what a reader reads at a point is the distance".
- **Before you choose, I would have the lane build the two remedies and rerun its battery.** Each is small. The PR would then carry crate figures; prototype counts misled it once already.

## For the orchestrator

**What I ran, and on which commit.**

- **The lane's branch** `oneround/conic-distance-walk-wip` at ee6d773be3 (merge base f4768a86f9), read through `FETCH_HEAD`: `conic_distance.rs` (the jet and `fourth`), and `half_angle.rs` (the cut rule, `SPLITS`, the clear and monotone tests) with `piece.rs`.
- **A Python model of that walk.**
- Sixteen starting pieces, their ends moved to shares of definite sign.
- Clear and monotone decided past `Kε`; a cut only at a share of definite sign; otherwise touch.
- Tangency under the width row; budget 4,096.
- The bound is a port of the lane's `fourth`.
- Three of the nine split shares are my guesses.
- **Rows.** The lane's nine torus shapes at the origin; circles of radius `R + s` in the bitangent plane, `s = ±1e-7, ±1e-6, ±1e-5`; ε = 1e-8, 1e-9, 1e-12; K = 10; whole turn.
- **Truth.** Sign changes of the distance at 40,000 samples: 2 on every carrier, the distance within `[−s, s]`, least crossing slope `s` per radian.
- **No crate run.** A probe of main at f4768a86f9 waited 26 minutes on the build slot behind another lane's release builds. I stopped it, so main's own verdicts on my rows are not measured. I rely on the lane's battery for them.

**The model reproduces the lane.**

| torus shape | as built | by cover | own amplitudes |
|---|---|---|---|
| 1/0.25, 4/1, 80/20, 400/0.5, 1/0.9 (18 rows each) | 8 answered, 10 touch | 16 | 16 |
| 100/0.01 | 12 answered, 6 touch | 16 | 16 |
| 600/300 | 4 answered, 12 touch, 2 exhausted | 12 answered, 4 exhausted | 16 |
| 100/99.9 | 2 answered, 12 touch, 4 exhausted | 6 answered, 10 exhausted | 16 |
| 300/299.99 | 0 answered, 12 exhausted, 6 touch | 0 answered, 18 exhausted | 16 |

On every shape the 2 rows left over are `s = ±1e-7` at ε = 1e-8, a touch under all three.

**The two remedies, as modelled.**

- **Monotone by cover.** A piece none of whose shares reads a definite sign is covered by sub-cells with no sign read at their joins. If every sub-cell's least slope is definite and of one sign, the piece is monotone.
- It is sound: the derivative keeps one sign across the union.
- It changes `subdivision`, which other doors share.
- The sub-cells count against the budget.
- **Own amplitudes, interpolated.** On a torus `F = G(G + 4Rρ)` with `G = δ(δ + 2r)`. I checked the identity against the centre form in 60-digit arithmetic.
- `F`'s jet comes from the distance's jet, which the lane has, and `ρ`'s by the product rule.
- `M₄ = Σ k⁴Aₖ`, with `Aₖ` from a 16-point transform of `F`'s point values.
- A clear margin is `min(least|F| / ceiling, reach)`. The ceiling is the cofactor's bound over the cell, within a reach of `16·Kε`.
- With a reach of `r/2` the nearly closed rings read as tangencies in my model (22 rows), so the reach matters.
- **Rounding of the interpolated sum** against 60-digit arithmetic, in metres at the least per-metre factor:
- 40 to 160 `u·size` on the six ordinary and thin shapes;
- about 1,000 on 1/0.9;
- 1e5 to 6e6 on the nearly closed rings.
- It enters a piece's margin times `w⁴/24`, which is 6e-5 on a starting sixteenth. On a circle only the first two harmonics are needed, which cuts the weight from 354 to 17.

**Other classes** (150 rows on 5 tori, ε = 1e-8 and 1e-9; answered as built / by cover / own amplitudes):

- winding miss, 90 rows: 75 / 75 / 77;
- winding with two shallow crossings, 30 rows: 8 / 24 / 25;
- along the tube, miss and shallow crossings, 60 rows: 50 / 50 / 50;
- steep crossings, 20 rows: 20 / 20 / 20.

**Cone** (72 rows: half-angles 30° and 70°, heights 1 and 50 m; answered as built / by cover / form with own amplitudes):

- shifted section ellipse, two shallow crossings, 36 rows (4 never leave the gap): 15 / 30 / 32;
- offset ellipse, a miss, 36 rows: 32 / 32 / 28.
- The form's 8 refusals on the miss rows come from my model's single whole-turn ceiling on the cofactor. That is the same shortcut that failed on the torus before I bounded it per cell.

**Model limits.**

- No root-slack meter, so the lane's six `Meter` refusals on 600/300 are not modelled.
- No interval lane.
- The cone's distance bound is my own port (`cos α·ρ₄ + sin α·Z`), which the lane has not built.

**What moved, and why.**

- From the distance with a rates bound to the polynomial's own amplitudes for the torus and cone.
- The evidence is the lane's crate battery, plus my model, which reproduces it and locates the cause.
- **Not moved:** values, signs and roots read from the distance at the point; nothing charged; nothing expanded about a centre; sphere and wall as built.

**My record on this question.** I have changed recommendation in rounds 2, 3, 4, 5 and now. Each move followed a measurement that lacked something: a pose class, a cofactor bound, the cut rule. Treat this one the same way: the lane's battery on a built version is the test, and I would not merge on the model.

**Not checked.**

- Main's verdicts on my rows.
- Whether the lane's 55 gained rows survive under the polynomial reading.
- The ellipse × torus door under either remedy. Its degree is four, so the full weight of 354 applies.
- Timing.
- Whether a cover rule disturbs the other doors that share `subdivision`.

**Housekeeping.**

- The worktree `~/.local/share/cad-work/designer-conic-r6-v2k8p5`, its `-target` and `-scratch` directories are removed and the worktree entry pruned.
- I stopped only my own queued probe process.
- `/home/user/cad` has an empty `git status`. The fetch wrote `FETCH_HEAD` only.
- I read no `analysis/*` branch, and no `designer-*` directory other than the one named.
