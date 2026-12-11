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
