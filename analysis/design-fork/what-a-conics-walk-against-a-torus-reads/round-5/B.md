## For Ev

**The question.** The readers that certify where a circle or ellipse meets a torus, sphere, cylinder or cone: what should they read, now that nothing may charge or pad rounding?

**Recommendation.** Every one of these readers reads the conic's distance from the surface, in metres, at the order the walk already has.

- **At a cell's middle:** the distance and its first three derivatives, as signed values.
- **Over the cell:** a bound on the fourth derivative, built from the rates the other report describes (how fast the conic's image moves in the half-plane through the axis).
- **This is the walk's present shape.** Its local contract today is "`F`, `F′`, `F″`, `F‴` at a parameter and a bound on `|F⁗|`" (`half_angle::Local`).

I withdraw the quartic I recommended last round. The two reports now agree on the function, and differ only in the order: the other report reads the distance at third order, I recommend fourth.

**Is the other report's third-order bound sound?** Yes.

- I re-derived it. Its first constant can be 1.155 instead of 3.
- I checked it, and my fourth-order bound, against high-precision differences: 0 of 14,822 samples over either bound.
- My round-4 claim was wrong. I said a higher-order bound on the distance has to bound the quartic's factor. It does not: it needs only the half-plane rates.
- What my argument had right is that the order sets the reach. A carrier winding round a tube of radius `r` at stand-off `s` costs about `(r/s)^(1/order)` cells. Third order runs out near `r/s = 100,000,000`.

**Measured on main** (`origin/main` at e4d8d50e3c, band 1e-8, whole turn):

- **Large tubes.** 192 winding carriers on 8 tori with tubes of 0.25 to 300 m, at 1e-7 to 1e-5 m off. Main answers 169, typically in 0.1 ms. Of the 23 refusals, 22 are shallow crossings refused on the root slack.
- **Fat rings and a 3e-8 m stand-off.** 72 carriers. Main answers 38 and refuses 33 as tangent.
- **Cone.** 108 ellipses standing 1e-7 to 1e-5 m off a cone along its oblique sections. Main answers 102, in 0.01 ms.

**Rows main answers today that each candidate would refuse** (prototype walks, budget 4,096 cells):

| rows main answers | distance, 3rd order | distance, 4th order | quartic, two-factor |
|---|---|---|---|
| the 66 rows of last round (57) | 0 | 0 | 0 |
| large tubes (169) | 34 | 0 | 0 |
| fat rings and 3e-8 off (38) | 11 | 3 | 2 |
| cone (102) | 2 | 0 | not run (the cone's own form: 0) |

- **Third order** refuses winding carriers 1e-7 m off tubes of 20 m and more, and 1e-6 m off a 300 m tube.
- **Fourth order** keeps all 169 large-tube rows, in 127 to 2,519 cells. The quartic takes 111 to 2,047.
- **The 3 rows fourth order loses** are on rings of 100 m and 300 m whose hole is 0.1 m and 0.01 m across the radius. The quartic loses 2 of the same 3.

**Why the quartic no longer earns its place.**

- Its one advantage was the winding case, and the distance at fourth order matches it.
- It needs the half-plane rates anyway, to turn its margin into metres. With the conic's plain speed there instead, a Villarceau circle on a thin torus took 511, 4,095 and 18,245 cells; with the half-plane speed, 31 to 63.
- So it is the distance's machinery plus a second function, on a ring torus only.

**What the recommendation costs.**

- A longer bound than third order: five terms, and rates carried to the fourth derivative. It is sample-checked, not proved.
- More work than main on hugging carriers: up to 2,519 cells where main takes about 0.1 ms. I did not time the new walk.
- Three newly refused rows in the fat-ring corner. That is a class to accept before it lands.

**What is left for you.**

1. **Third or fourth order.** A measurement settles it unless you accept the refusals.
 - Third: a shorter bound; refuses 45 of the 207 winding rows main answers.
 - Fourth: a longer bound; refuses 3.
2. **The cone.** This is a trade, not a measurement.
 - The distance: one helper serves all four surfaces; 7 to 1,641 cells on a hugging ellipse.
 - The cone's own degree-two form: 1 to 11 cells; a second kind of function, with its own conversion to metres, for the cone alone.
 - I recommend the distance.
3. **The wording** of PR 7523 and the optional README sentence, as the other report gives them. I agree with both.

## For the orchestrator

**What moved.**

- I withdraw the quartic and move to the distance, which is the other report's function.
- What moved me is its third-order bound. It is sound, and it shows the winding cost is the order, not the function.
- A second thing moved me: giving my two-factor walk a sound conversion to metres. Last round's prototype used the cofactor at the cell's middle, which I had flagged as owed. Bounded over the cell with the conic's speed in space, it ran past budget (18,245 cells). It needs the half-plane speed.

**What did not move.**

- Third order is not enough. On rows main answers it newly refuses 34 of 169 on large tubes, 11 of 38 at the corners, and 2 of 102 on the cone.
- The other report's table stops at `r = 0.25`. My run of its bound agrees there within a factor of two: 511 to 623 and 1,023 to 1,427 cells against its 764 to 804 and 1,748 to 1,952.

**Question 1: the bound against my square-root argument.**

- With `γ` the image in the half-plane and `g` the distance to the core point: `δ‴ = 3(γ′⊥·γ″)/g − 3δ′|γ′⊥|²/g² + n̂·γ‴`.
- So `|δ‴| ≤ 1.155v³/g² + 3vA/g + J`, and the report's constant of 3 is safe.
- My argument was wrong as an exclusion: the bound needs `ρ`'s rates through the squared axis distance, and nothing of the quartic.
- It was right that the order sets the reach. The report's claim that third order "suffices" holds only up to about `r/s = 1e8`.
- The report's "third order, which is the order the shared walk already uses" does not match `half_angle::Local`, which carries three derivatives and a fourth-derivative bound.

**Question 2: is my round-4 argument answered?** Yes, for the function. The fact that main answers large-tube winding is answered by fourth order, not by third.

**Question 3: the final state.**

- **One rates helper.** From a conic and a cell it bounds the first four derivatives of `ρ` (or of the distance from a sphere's centre) and of the height. Its inputs are the squared-distance form's two amplitudes and the height's one.
- The recurrences are `ρ′ = S′/2ρ`, `ρ″ = S″/2ρ − ρ′²/ρ`, `ρ‴ = (S‴ − 6ρ′ρ″)/2ρ` and `ρ⁗ = (S⁗ − 8ρ′ρ‴ − 6ρ″²)/2ρ`, each over the cell's least `ρ`.
- **Torus doors.** `δ = hypot(ρ − R, z) − r`, with `δ` to `δ‴` read signed at the middle.
- Bound: `|δ⁗| ≤ 3v⁴/g³ + 12v²A/g² + 3A²/g + 4vJ/g + K`, with `g` the least distance to the core over the cell.
- It comes from `δ⁗ = 3a_t²/g + 4p_t j_t/g − 12p_t p_n a_t/g² − 6p_t² a_n/g² − 3p_t⁴/g³ + 12p_n² p_t²/g³ + k_n`, where `p`, `a`, `j`, `k` are the image's four derivatives split along and across the direction to the core.
- A cell that may reach the axis or the core is decided on its value alone.
- **Sphere and wall.** `D − R` through the same helper.
- **Cone.** `ρ cos α − h sin α` through the same helper, unless Ev takes the form.
- **What goes.** Both harmonics structs as walked objects, the quartic and its jet, `ring_floor` and the F-to-metres ratios, `CEILING_PAD`, the noise charges, and the half-angle ladder in these doors.
- **Sequencing.** As the other report lists it, with the walk's contract kept at its present order rather than lowered.

**Measurements, and how.**

- **Crate.** Three throwaway tests in a detached worktree of `origin/main` at e4d8d50e3c, built and run through `local-scripts/with-build-slot.sh` in the foreground. The 192 large-tube and 72 corner rows went through `circle_torus_roots`, and the 108 cone rows through `conic_quadric_roots`. All passed as probes.
- **Prototype (Python).** Walks: two-factor quartic; distance at second, third and fourth order; on the cone, the distance at the three orders and the form.

| cells on rows the walk keeps | 3rd order | 4th order | two-factor |
|---|---|---|---|
| last round's along rows | 7 to 43 | 7 to 31 | 1 to 27 |
| last round's winding rows | 39 to 1,023 | 27 to 775 | 19 to 743 |
| large tubes | 255 to 4,095 | 127 to 2,519 | 111 to 2,047 |

- **Cone, all 108 rows.** Second order ran past budget on 34 and third on 4 (2 of which main also refuses). Fourth took 7 to 1,641 cells and the form 1 to 11.
- **Soundness sampling.** Decimal arithmetic at 70 digits, on 1,368 cells and 14,822 samples. The closest approach to a bound was 0.9996, on carriers along the tube. On winding carriers it was 0.11 or less at third order and 0.07 or less at fourth.

**Prototype limits.**

- No `Tolerance` door, no tangent pose and no slack meter.
- The two-factor walk was given the distance's value-only clear and the half-plane speed in its metres conversion. Without the first it left cells unresolved near a fat ring's axis.
- Budget counts are my prototype's subdivision, not `half_angle::subdivision`.

**Not checked.**

- Rounding of the third and fourth rates and of the fourth-order bound. Earlier rounds measured only the distance (0.8 u·size) and the first two rates (2.6 u·size).
- Timing of the new walk.
- Sphere and wall at fourth order.
- The ellipse × torus door and the interval lane on main.
- The cone form's conditioning at needle and flat half-angles.
- A carrier that passes through a nearly closed ring's axis. The prototype divides by zero there; I ran no such row.
- Whether any body the modelling API builds makes these carriers.

**To report before landing.**

- The three corner rows fourth order newly refuses: `R=100, r=99.9` at 1e-7 inside; `R=300, r=299.99` at 1e-5 and 1e-7 inside.
- If a unit lands third order instead, the 47 rows in the Ev table's third-order column.

**Housekeeping.**

- The worktree `~/.local/share/cad-work/designer-conic-r5-q7m4x1`, its `-target` and `-scratch` directories are removed and the worktree entry pruned.
- `/home/user/cad` has an empty `git status`. Nothing was committed or pushed.
- I read no `analysis/*` branch, and no `designer-*` directory other than the one named.
