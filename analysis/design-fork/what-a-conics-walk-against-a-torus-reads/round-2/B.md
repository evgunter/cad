## For Ev

**Recommendation (likely).** The readers stop reading a conic's form against a surface as one expansion about the conic's centre. Every form here is built from two elementary forms along the conic: a squared distance from a point or an axis (degree 2) and a height above a plane (degree 1). A sphere's or a wall's form is the first. A cone's is the first less a multiple of the second squared. The torus's quartic is `F = A² + 4R²(z² − r²)`, with `A` the squared distance from the torus's centre less `R² + r²` and `z` the height above its equatorial plane. The readers read the two elementary forms and combine them by the surface's formula, in both parts of the walk:

- **The function whose sign is read**: `F, F′, F″, F‴` at the cell's middle (a cell is one piece of the turn the walk is deciding), plain at `f64`. `A` is set up about the point `k` of the tube's core circle nearest that middle, so `R²` leaves before anything is squared. This is the setup `geom_core::spline::compose::TorusPose` already holds for spline composites. It falls back to the torus's centre where those terms are the smaller (a fat ring's inner equator).
- **The remainder over the cell** (the bound on `|F⁗|`): each elementary form's own amplitudes round the turn (`|A⁽ʲ⁾| ≤ a₁ + 2ʲa₂`, `|z⁽ʲ⁾| ≤ a_z`), combined by the product rule with `|A|` and `|z|` read at the middle. It is a sum of products of non-negative bounds. A sphere or a wall keeps today's `Σ k⁴Aₖ`, without its charge.
- **Whole-turn questions** (least and greatest residual, `conic_form_sup`): the residual read at the point the phase names, plus or minus amplitudes. An amplitude that is a difference of squares is formed as a product of lengths, `(a − b)(a + b)`.
- **No reader reads an expansion's constant or its value.** The root-count bound is the degree, which the kinds give.

What holds a rounding bound then has nothing to cover and goes: `SubdivisionFrame::noise`, both `terms` fields, the `Rounded` in the jets, the circle walk's 16× "dropped" charge, `CEILING_PAD`, `Terms::Harmonics`, and the quartic's own five harmonic pairs with their 25-product expansion. The `F`-to-metres ratios stay: they are geometry. The root slack's rounding share becomes the tangent pose decided first, its band reaching by the rounding reach.

**Premise check (sure; measured with exact rationals against `f64` on identical inputs).**
1. **The rounding is in one place: the value of an expanded form.** On a torus `R = 100`, `r = 1e-3` the form about the centre is off by 1.6e-9 to 1.9e-9 m at a crossing. Set up as above it is off by 1.2e-14 to 1.9e-14 m, the same as the distance to the tube (0.7e-14 to 1.1e-14 m). On a fat ring (`r = 0.99999 R`) at the inner equator the core setup alone is off by 2.6e-15 m and `TorusPose`'s choice by 5e-17 m. Neither setup divides by anything that vanishes.
2. **The derivatives are not the problem.** `F′, F″, F‴` are off by the same amount in every setup (within 3×); `F′` by about `u·R·a/2r` per radian (`a` the carrier's size, `u` the rounding unit). That is the tube's normal read at a rounded point, and the distance's slope has it too. So today's jet charge exists for the value alone, and deleting it without the re-posing certifies the false miss its pinned row describes.
3. **Amplitude sums do come out low, by amounts the size of a point's own rounding.** Where a sum is small it was low by at most 6 `u·size` on a sphere or wall (6.1e-13 m/rad⁴ on a 1 km carrier), 13 `u·size` for the quartic's own sum and 33 `u·size` for the two-factor bound. Where it is large, by at most 9e-16 of itself.
4. **What is costly is bounding the remainder by the carrier's speed**, or reading the distance to the tube: table below.
5. The brief says both walks read `conic_torus_jet`. Only the circle's does; the ellipse's reads the harmonics with `noise`.

**Ratified text to change.**
- The CONIC row `the-certified-lanes-harmonics-of-a-conic-are-formed-about-its-centre` records your answer to PR 7523 as: the conic polynomial "answers values and derivatives with a rounding bound read at the point, … the magnitude its rounding is metered against". That contradicts "Float rounding" (PR 8299), the later principle. Wording: *values and derivatives at a point, and the amplitudes of its derivatives round the turn.* The same record lists the torus as a degree-4 polynomial; under this answer the torus's entry is its two elementary forms and the formula. The sentence was written by an agent in the commit that opened the CONIC track; I did not open the PR's thread. (sure on the conflict, likely on the wording)
- "Float rounding" gains one sentence: *A form along a carrier is read at the carrier's point, set up about a point near it; its expansion about a centre gives amplitudes, and no value.* (likely)

**The final states.** All four read the function as above. They differ in what bounds the remainder. The table counts cells per whole turn in a prototype walk, band 1e-8 m. The walk's budget is 4096 cells, past which it refuses.

| carrier | A two factors | B quartic's own sum | C speed over the cell | D distance, order 2 |
|---|---|---|---|---|
| 15 ordinary crossings | 19–209 | 19–199 | 25–167 | 35–12 437 |
| circle along a thin core, `R/r` 1e3 to 1e8 | 3–15 | 3–15 | 255 to 157 995 | 8191 to >300 000 |
| circle round the outer equator, 1e-7 m off | 1–7 | 1–7 | 4095 to 262 143 | >300 000 |
| ellipse hugging the core | 47, 79 | 47, 79 | 623, 3695 | 51 835, >300 000 |
| circle round a meridian, 1e-7 m off | 63–1525 | 1–5 | 63–2047 | 1023–262 143 |
| circle 1e-7 m off a 1 km sphere | (its sum) 1 | — | 2047 | — |

- **A — the two elementary forms' amplitudes (recommended, likely).**
  - Makes true: the walk's two parts are the same two forms, so they agree by construction; the torus has no expansion of its own; every bound is a sum of bounds.
  - Example: a circle of radius 100 running 0.2 mm off the core of a 1 mm tube. `A` barely varies along it (`a₁ = 0.04 m²`), so the whole turn clears in 3 cells. A speed bound reads `|A′| ≤ 2|q|a = 2e4 m²` and takes 4095.
  - Leaves: no credit where the two forms cancel each other (a carrier round a meridian: 1525 cells at `r = 100 m`, inside the budget).
  - Reversible to B by swapping one bound.
- **B — the quartic's own `Σ k⁴Aₖ`, without `noise`.**
  - Gains: the tightest bound everywhere.
  - Costs: the torus is then stated twice, once set up for the jet and once expanded about the conic's centre for the bound, and the bound is a difference of large products. Its soundness rests on that difference staying small in amount (item 3, measured), not on its form.
  - Coherent. I lean to A (unsure between the two).
- **C — the carrier's speed over the cell.** It is never low except by `u` of itself, but it gives no credit to a carrier running along the surface: thousands of cells, past the budget on thin tubes and at the budget on a 100 m tube. Answers that stand today become refusals. Against. (likely)
- **D — the distance to the tube with a second-order remainder.** Past the budget on a long ellipse and on any carrier along the tube, and its jet divides by the distance to the core and to the axis. Against. (sure)
- Keeping the harmonics with a wider band, or leaving it to `Interval`, are excluded by "Float rounding" itself. (sure)

**The half-angle ladder** is a quartic in `tan(θ/2)` built from the centre expansion's coefficients, constant included. Today it runs first, only its refusals are kept, and it meters `noise`. Under this answer it has nothing left it may read. Two coherent states:
- it leaves these doors, as the open row `half-angle-ladder-escalates-in-its-own-metric` proposes;
- its coefficients are rebuilt about an anchor from jets, as the PR 7523 record provides, with no rounding meter.

I lean to its leaving (likely): its answers are already dropped, and that row measured it escalating 113 of 600 poses, 8 after a change to the ladder's own scale alone. The record's ladder clause goes with it.

**Is this a fork?** What the function reads: no, one answer. The remainder: A or B is a real choice; C and D fail on measured cost. The ladder: a choice of two, leaning to removal.

## For the orchestrator

**What moved.**
- **The torus walk's function (your difference 1): moved.** I withdraw the distance walk. With `TorusPose` in hand the quartic has a setup that is polynomial, conditioned as well as the distance (item 1) and never singular. That answers my round-1 objection that a polynomial jet needed a division by `ρ` or two formulas: it is two formulas, and `TorusPose::of` already chooses. Measured, the distance walk exceeds the budget (column D).
- **The ladder (difference 3): partly moved.** Round 1 said it stops as part of this answer. It is a choice of two states, because the PR 7523 record gives the ladder coefficients about an anchor. What does not move: the doors' unit cannot finish with the ladder still reading the centre coefficients and `noise`.
- **Adopted from the other report:** the PR 7523 conflict; amplitudes formed as products of lengths; `TorusPose`; that the jet charge covers the value alone (I re-measured it).

**What did not move.**
- **The remainder is amplitudes, not speeds (difference 2).** The other report's objection is true in sign and not in amount. Every amplitude sum can come out low, by up to 90% of itself where it is tiny. In amount that was at most 6.1e-13 m/rad⁴ in the quadric poses and 4.5e-12 m/rad⁴ on a 1 km torus (two-factor bound; 1.6e-12 for the quartic's own). A whole-turn cell multiplies it by π⁴/24 ≈ 4; the unit should check that against the admission rule's chain length. A speed bound costs the budget (column C).
- **New since round 1:** the torus's remainder through its two factors. Neither report had it. It came from asking why the speed bound lost the credit along the core.
- Roots are placed and bands read by the distance at the point, as both reports say.

**Your reading of the three differences** matches both texts. One correction: your message says the other designer did not find `TorusPose`. The other report cites it (its first bullet and its list of errors in the brief). I am the one who missed it: my `git grep` was cut by `head` behind `PlaneTorusPose` hits.

**What was measured, and how.** Python only, in a scratch directory of my own, now removed. No cargo, nothing at `Interval`, repository untouched (`git status` empty).
- *Forms*: 24 poses built through tube points, 12 or more parameters each (at the root, 1e-7 and 1e-4 rad off), `f64` against `fractions` on the same inputs; the centre, core and `TorusPose::of` setups, and the distance.
- *Lowness*: 10 sphere and wall families and 6 torus families (along the core, near a Villarceau circle, a meridian, a parallel, generic at two sizes) in a randomly turned frame, on three tori. `size` is centre offset + semi-axis + `R`.
- *Cells*: one walk (order-4 Taylor at the middle, clear / monotone / bisect), four remainders, about 60 poses. Cells count every node visited. The two-factor bound was checked against sampled `|F⁗|` in every cell of 35 of them (ratio at most 1.00).
- *Prototype limits*: no `Tolerance` door (a cell clears on a margin over 1e-8 m; a cell under 1e-9 m of arc is refused); `F` per metre read at the cell's middle; no tangency setup. On a pose tangent to 1e-14 m every remainder certified spurious roots (16 against a bound of 8). The tangent pose decided first is what prevents that; the prototype does not test it.
- In-band grazes (±3e-9 m) were refused under A, B and C alike. Fat rings (`r` 0.99 and 0.999 of `R`): 47 to 71 cells under A, B and C.

**Not checked.**
- The cone. Its form is built from the same two elementary forms, so I expect the two-factor bound to carry over; not measured.
- An ellipse held on its arc with a far centre, under any remainder.
- How the crate's own walk (`half_angle::subdivision`, its `RootSlack`) behaves with these bounds. The counts above are the prototype's.
- What today's walk answers on the along-the-core poses. I expect few cells, since `Σ k⁴Aₖ` is small there, so C would turn answers into `Exhausted`. I did not run it.
- PR 7523's and PR 8299's threads. The "Float rounding" sentences trace to commits 31576a6c6e and f8cc36edf5, both `[ev]` PRs; the PR 7523 clause to 9488c8ca16 ("CONIC opens").
- Branches `analysis/*` and `oneround/reposing-census`, as told.

**Sequencing.** The value's setup and the charges' deletion can land for the torus walk alone, as the other report says. The remainder choice (A or B) is one function either way, so the unit can land A and measure B on the crate's own rows before the quartic's expansion is deleted. `conic_residual_extremes` and `conic_arc_residual_range` have no callers outside `implicit.rs`, its tests and the re-export (checked in round 1), and U0 already lists them for deletion.

**Off the question.** `CEILING_PAD` in `ring_floor` is a pad on well-conditioned products, already unit U1's. The whole-turn `f_per_metre_hi` reads the carrier's whole reach; read at the cell it would be tighter on kilometre carriers. That belongs with the walk's unit; not filed.
