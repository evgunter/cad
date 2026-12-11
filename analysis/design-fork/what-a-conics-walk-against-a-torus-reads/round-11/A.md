## For Ev

**The decision.** This sets how a walk along a circle or ellipse certifies where it meets a torus, sphere or cylinder wall, now that no `f64` site may hold a rounding bound.

**Recommended:**
- The walk reads the distance at the point. On a torus it steps the surface's polynomial, formed from that distance.
- A root is placed by a near-tangent test first. Where that test is undecided, the distance is read at `Interval` on either side of the root.
- A root that cannot be placed refuses only over the bracket in which it is proven to lie.

Built and measured, this places every root within ε, newly refuses 17 carriers that main answers, and answers 193 that main refuses.

**What you are asked:**
- accept those 17;
- or ratify one new rule that would let the undecided arm read in double-double. That form refuses none of the 17, but is not yet measured with a sound window.

**Terms.**
- **Walk:** it cuts the curve's parameter into cells. On each cell it bounds a function that vanishes on the surface, using the function's value and three derivatives at the cell's middle plus a bound on its fourth derivative over the cell.
- **Root step:** it places each crossing within ε of arc of the true one, or refuses.
- **Main:** the kernel today. Its root step holds an `f64` estimate of rounding (a *charge*).
- **The rule in force** ("Float rounding"): "a rounding bound is not a value a site holds: at `f64` nothing reads, combines or decides one. What must account for rounding is evaluated at `Interval`, whose enclosure is the bound."
- **Admission floor:** the ratified rounding allowance for a short `f64` chain, 16 units of rounding per metre of the run's box.
- **Rounding reach:** that floor restated as a length, against the band's headroom (K − 1)·ε.

**The state.**
- **Read at a point:** the distance from the surface, in metres. On a torus that is `δ = hypot(ρ − R, z) − r`, with `ρ` the distance from the axis and `z` the height over the equator. Signs, bisection, roots and margins come from it.
- **Stepped on a torus:** `F = G·(G + 4Rρ)`, with `G = δ(δ + 2r)`.
- `F` is the distance times a factor that is positive on every torus the kernel holds, so `F` and `δ` always agree in sign.
- `F`'s jet at a cell's middle comes from the distance's jet.
- **The bound over a cell:** along a circle `F` is a trigonometric polynomial of degree two; along an ellipse, of degree four.
- Its values at 16 points round the turn fix it, and `Σ k⁴·|Aₖ|` over its amplitudes bounds its fourth derivative.
- The 16 values and their transform are computed in double-double and rounded once, so the sum carries only its final rounding.
- Nothing is expanded about the curve's centre.
- **Sphere and wall:** the distance is stepped, bounded from the amplitudes of the squared distance.
- **The root step:**
1. **Pose first.** Decide `reach·|δ′|/|C′| − L`. Here `reach` is the run's rounding reach, read through the one `Tolerance` door. `L` is `|c − o| + the curve's larger radius + R`: the curve's centre `c`, taken from its stored point, measured from the surface's centre `o`. The point is read as `(c − o) + a·û cos θ + b·v̂ sin θ`. If the result is definite, the root is placed.
2. **Undecided arm.** Read the distance at `Interval` at the root ± ε/2 of arc. If both enclosures have definite, opposite signs, the root is placed.
3. **Refusal window.** Otherwise widen the bracket outward from ε/2, doubling, to the narrowest one whose ends read definite opposite signs at `Interval`. That bracket is where the root is proven to lie, and the carrier refuses as a tangency over it alone. If no such bracket fits inside the walk's monotone piece, it refuses over that piece.
- **The cone:** it follows the torus, with its quadratic form read as the distance times `ρ cos α + z sin α`. It is unbuilt and lands later with its own figures.

**The crate's figures.** The battery is 2,982 carriers on nine torus shapes, plus spheres and walls, at ε 1e-8, 1e-9 and 1e-12. The carriers wind round the tube, run along it, lie in a Villarceau circle's plane, or stand a constant distance off. Main answers 1,856. Every root was checked by position against the exact oracle. No state below changes a decided answer to a different one.

| root step | answered | main answers, now refused | main refuses, now answered | roots off |
|---|---|---|---|---|
| main's charge kept (excluded by the rule) | 1,919 | 6 | 69 | 0 |
| charge deleted, nothing in its place | 2,381 | 0 | 525 | 180 carriers past Kε |
| pose only | 1,891 | 102 | 137 | 0 |
| **recommended state, all torus, sphere and wall walk doors** | **2,032** | **17** | **193** | **0** |
| pose, undecided arm in double-double, refusing over root ± Kε | 2,138 | 1 (the wall's remaining charge) | 283 | 0 |

- **The extended battery** (3,426 carriers, including the nearly closed rings R 10 / r 9.9999 and R 495 / r 494.99): the recommended state answers 2,338, refuses the same 17, and answers 258 that main refuses.
- **The refusal window, on 864 carriers** whose arc begins at or just beside a true crossing:
- refusing over the proven bracket misses no crossing;
- refusing over root ± Kε misses 34 crossings, so that window is rejected.
- **Cost:** 0.26 s for the battery against main's 0.13 s.
- **Rejected:**
- the distance stepped on a torus (89 of main's answers refused);
- main with its charge deleted (roots up to 2e-4 m off);
- more starting pieces on nearly closed rings (the sum is still past the floor).

**What newly refuses against main** (your standing condition): 17 carriers. All are near the origin and all refuse as a tangency. Main places each of them correctly.

| torus R / r | carrier | ε | stand-off s | main |
|---|---|---|---|---|
| 4 / 1 | circle along the tube, tilted 1e-6 | 1e-9 | ±1e-6, ±1e-7 m | 2 crossings (4 rows) |
| 600 / 300 | along the tube, tilted 2e-4 | 1e-9 | ±1e-5, ±1e-6, ±1e-7 m | 2 crossings (6 rows) |
| 1 / 0.25 | along the tube, tilted 2e-4 | 1e-12 | ±1e-5, ±1e-6, ±1e-7 m | 2 crossings (6 rows) |
| 100 / 0.01 | in a Villarceau circle's plane | 1e-9 | −1e-5 m | 1 crossing (1 row) |

- **Example body:** a torus of R 4 m, r 1 m, and a circle running along its tube, tilted 1e-6 and standing 1e-6 m off it, at ε 1e-9. Main certifies two crossings. The state refuses.
- **Why they refuse:** each is a crossing so shallow that the distance's `f64` enclosure is wider than the distance's change over ε/2 of arc. Main places them through its estimate.
- **Spheres and walls** under the new root step newly refuse none.

**What is yours.**
1. **The undecided arm.**
 - **(a) `Interval`, as above.** Every placed root is shown placed. It refuses the 17.
 - **(b) Double-double**, under one new clause of "Float rounding": a chain on the stored data read in double-double and rounded once decides its sign past a double-double admission floor of 16 units of double-double rounding per box metre. That stands on the same footing as the `f64` floor.
   - Without that clause, a sign read off a double-double value is *believed*: nothing holds or encloses its error.
   - With it, the sign is decided past a ratified floor, as every `f64` decision is today.
   - Its run with the proven-bracket window is still owed. With the unsound window it refused none of the 17 and placed every root.
 - **Recommended:** (a) unless that run shows (b) placing every root and missing no crossing. Then (b) is your ratification to give or not.
2. **The cone:**
 - **(a) Recommended:** it follows the torus and lands later with its own run. A model answers 32 of 36 shifted-ellipse carriers this way, against 15 with the distance stepped.
 - **(b)** Hold this PR for it.
3. **Main's charge kept as an exception:** not recommended. It refuses 6 and needs your exception to the rule.

**This PR's four decisions.**
1. **What readers read.**
 - It stands, and replaces PR 7523's third decision.
 - Every reader reads the distance at the conic's point, with nothing charged.
 - Added: on a torus the walk steps the polynomial formed from that distance, bounded from amplitudes interpolated in double-double. Roots are placed by the root step above.
 - "Rejected: the surface's own polynomial" goes, replaced by the rejected list above.
2. **The cone:** choice 2.
3. **What newly refuses:** the 17 above. Every earlier count is superseded.
4. **The README sentence:** "What a reader reads at a point is the distance to the surface. On a torus the walk steps the surface's polynomial formed at the point from that distance; a bound over a cell comes from amplitudes of a simple form, or of that polynomial interpolated from values at points read in double-double, never from an expansion about a centre. A root is placed where its crossing's pose at the run's rounding reach is definite, or where the distance read at `Interval` brackets it within ε; an unplaced root refuses over the narrowest bracket that proves where it lies."

## For the orchestrator

**What moved me.**
- **The matched frame closes the double-double reading's soundness question in its favour.** Against an oracle on the same stored `û` and exact `n̂ × û`, all 102 row-roots fall within ε. The 117 misses were the probe's `f64` products.
- **The window.** I accepted ± Kε last round as "fixed". The edge carriers show it misses 34 crossings, so that point is answered against me. The proven bracket (W2) is sound and costs nothing on the batteries.
- **The class falls from 51 to 17** under the landing state.

**What did not move me.**
- The other report argues, from conditioning, that the double-double reading is dropped "even matched". That holds for D *without* a pose, and the pose stays first. Its undecided arm meets exactly those shallow crossings, and there LD placed every root within ε even of the polar-factor oracle.
- What remains against LD is the rule, not soundness.

**What a double-double sign is under the rule.** It is not an `f64` value holding a bound, and it is not an `Interval` enclosure either. Decided "as an enclosure's sign" at a zero band, it is believed: the code holds nothing that shows its error is smaller than `|δ|`. For a root it places to be *shown* placed, the code must hold one of two things:
- **(i) A ratified double-double admission floor.** For example `16·u²·box`, in the `Tolerance` door beside the `f64` floor, with the sign decided past it. At root ± ε/2, `|δ|` is about sine·ε/2, around 1e-16 m, against a floor near 1e-28 m. This is Ev's ratification.
- **(ii) An `Interval` with double-double endpoints and directed rounding.** It needs no new rule, but it is a new type, and unbuilt.

An a-priori error constant written at the site is excluded. `ssi::compensated`, which carries a bound per value, is excluded for the same reason.

**My round-10 argument.**
- On D: answered in D's favour. It survives only as LD's arm, behind (i) or (ii).
- On the window: answered against me.

**Did I re-run anything?** No. I take the lane's figures (probes `4d5b75f80`, `c3c286fec`).

**The final state, complete.**
- **Places a root:** the local-lever pose, definite.
- **Undecided arm:** `Interval` at root ± ε/2, or double-double under (i) if Ev ratifies and the owed run passes.
- **Window:** W2. Refuse over the narrowest bracket proven by the arm's own reading, doubling from ε/2; otherwise over the piece.
- **Sphere and wall first-harmonic arm** (`sphere_first`, `harmonic_constant_as`, `conic_quadric_first_root_slack`, still charged, 12 refusals):
- Delete it, and route its carriers to the walk arm, which is already uncharged and refuses none of main's answers.
- Owed: one run of that routing on v2 and v3, reporting the carriers main answers that are now refused. Any such class goes to Ev before landing.
- **The cone's ladder door:** out of this unit.

**When the owed run (`lane-final.md` section 7) arrives.** It covers LD with a W2-shaped window, in two forms, with the sphere and wall walk arms swapped in.
- **If** either form shows 0 roots past ε on v2 and v3, 0 missed crossings on the 864 edge carriers, and fewer than 17 of main's answers refused:
- the state is LD with that window, provided Ev ratifies (i);
- the form with `Interval` bracket ends is preferred, since only its arm needs the clause;
- Ev's question is the clause, with the class that LD leaves.
- **If** either form shows any root past ε or any missed crossing, or refuses 17 or more: drop LD. The state is L + I2 + W2 as built, and Ev's question is accepting the 17.
- **The lane's answer on what accounts for the double-double rounding:**
- "Taken as exact" confirms that it is believed, and (i) is what Ev is asked.
- An enclosure argument would be (ii) in all but name. Ask that it be built as a type, not held as a constant.

**Not in the tree.**
- A bound-free double-double in `geom_core` beside `Real`, promoted from `conic_oracle::exact::Dd`. The 16 points need add, multiply and the five constants of π/8; `ρ` needs its square root. Sine and cosine are needed only for LD's arm at an arbitrary θ.
- `ConicDistance::value` at `T = Interval` in `crates/geom-brep/src/conic_distance.rs`, decided through `Band::enclosure_sign()`. The probe uses a separate evaluation.
- The lever read from the stored point, already shown to move no verdict.
- For (i), the floor in the `Tolerance` door.

**For the orchestrator only.** On 78 edge carriers whose arc starts within 1e-5 m after a crossing, every window reports one meeting more than the oracle counts strictly inside the arc. It is the end rule, not the window, and it decides the same as main (decided→different is 0). It may deserve its own issue.

**Housekeeping.** I ran nothing this round and made no scratch directory. `/home/user/cad` is untouched.
