(designer A, reach-lengths fork) Revised report with addendum 1 folded in; it replaces my earlier report. Recommendation unchanged. What changed: premise 1 is corrected (cone on-surface residuals are bare on main as well), and a new section reads the implementer's figures. Whole report follows.

# Reach lengths: designer A

## Recommendation (likely)

**In the final state the floor owes these carriers a re-minting, not a refusal.** Every analytic carrier whose far length is a *derived* datum (a plane's or line's origin, a cone's apex, a circle's, sphere's, cylinder's or torus's centre) is minted about a point of the piece it serves. The far datum is derived wherever a reader needs it, and never stored. The door refusal stays as the backstop for a carrier that no construction holds locally. A reading that truly needs the far point *as a point* (a closed form through a far centre or apex) refuses at that reading, typed, under the Re-posing bullet's existing clause: "the pose's band also reaches as far as the quotient's lever passes the run's rounding reach". It is not refused at the door.

The reason: the tree already holds this principle, and the refusal contradicts it. Re-posing says "A stored form that loses digits is re-minted in a well-conditioned form ... a construction whose centre runs off at a pose it can reach holds the arc"; the ellipse does it (`Held::Arc`). An apex is `axis point − r/slope`, a centre `point + normal/κ`: quotients by what vanishes at a reachable pose (cylinder, flat). A quotient a re-posing removes is re-posed; only an irremovable one widens the band. The door refusal treats a removable quotient as irremovable.

**Sequencing (likely).** The floor unit lands now with the door refusal, as approved. It is the only thing that makes the promise ("no posed reading is decided on the wrong side of the band") true for bare readings. The holds then land class by class, and each lifts its own refusal:
1. Planes and lines, re-anchored at mint (M). This removes N2 entirely.
2. Cones held as (axis point at the piece, radius there, slope), STEP's own form (L–XL). This lifts N1.
3. Circles, spheres, cylinders and tori held about the arc, as the ellipse already is (XL). This lifts N3.

Between the floor unit and step 3, N1 and N3 refuse at default ε. I judge both *plausibly natural* (below), so under Ev's PR 9580 condition they go back to Ev with this order attached. The other order waits to land the floor until steps 1–2 are done. It removes the natural-looking N1 refusals from the interim. It leaves main's exposure as it is, which is under the band at every named row (addendum).

## Premise check

1. **"PR 9580 makes every rounding site bare" is false, but this matters less than I first said (sure / likely).** The branch keeps main's charges: 169 charge calls on main, 170 on the branch, and the ten sites are untouched. But the implementer's addendum shows that cones' on-surface residuals (`carrier_on_surface`, `within_band`) carry no lever charge on main either. Only some pair-section readers charge the apex lever (`pair_section/cones.rs`, `cone_torus.rs`). So main already reads N1 bare, and the door ask is the first guard those residuals get.
2. **The question is one level down (likely).** The issue is evidence of "a value stored that should be derived": carriers store far, ill-conditioned data (the apex, centre or origin) where the user's piece is near. What the floor owes is settled by the carrier's form, not by the floor.
3. **Your red note misreads the message (sure):** "longer by 1.47e6 m than 2.533e6 m" puts the apex at ~4.0e6 m, as the row has it. The message is right.

## What the reach guards (measured)

Bare `f64` reading near the piece, every input in the box but the stored length L, against 80-digit exact arithmetic (random axes, points within 5ε; scratch script). Worst error over 1,500 trials, in ε:

| reading | L = R | 4R | 16R |
|---|---|---|---|
| plane `n·(p−o)`, far origin, default / least | 0.32 / 0.30 | 1.27 / 1.10 | 4.6 / 5.2 |
| sphere `abs(p−c)−r`, far centre | 0.54 / 0.45 | 2.3 / 2.0 | 8.4 / 6.7 |
| cone `rad·cosα − h·sinα`, far apex, r = 1 | 0.30 / 0.28 | 1.2 / 1.2 | 5.6 / 4.5 |

- Error ≈ 2u·L, linear in L: the stored carrier is exact, *reading* it rounds at the far length. A wrong side needs 9ε (the band at K = 10): ~16–30R for these short readings; ~2.7R inferred for the longest (sphere–torus gap, 12u). So 32u·L is the right *guarantee* line (sure); no named row reads wrong today.
- Held about a point of the piece, every reading's longest length is in the box. A huge radius held on the arc is read only in posed products (`−2R·sin²(t/2)`), so `Held::Arc` listing only its anchor is right.

## Per class

- **N2, planes and lines (sure).** The origin is gauge: only the (u, v) or t parameter reads it. Re-anchor at mint to the piece's foot, before pcurves, computed error-free once (or at `Interval`, refused past ε); plain `f64` moves the plane ~1ε at 5.3 km, least ε. Refusal is never owed. This then makes `[geom-brep.face-anchored.datum]`'s read-time slide unnecessary for planes, so revisit that rule.
- **N1, cones (likely).** The apex is `p − r/slope`. Storing it is the stored form that "loses digits" at the cylinder pose. Holding the cone as (axis point at the piece, radius there, slope) removes the far length. Apex readers (rulings, apex vertex, mesh fans) are needed only where the piece reaches the apex, which is in the box. The section closed forms through the apex derive it, and refuse at the reading when its lever passes R. Snapping to a cylinder is not an option: the wall is 60–150ε off parallel, past Kε, so it is a cone.
- **N3, circles, spheres, cylinders and tori (likely).** Same argument, with κ = 1/R and the flat pose. Hold about the arc as the ellipse is held. Closed forms reading the centre as a point (sphere–torus gap, coaxial tube, cone–sphere, pair sections) derive it, and refuse at the reading past R. This is the one place a valid body still refuses in the final state, at an operation and not at the body. Example: at least ε, a Boolean of the 5 km mirror against a torus.

## Natural or not (the Ev condition)

- **Least ε: nothing natural (likely).** Sub-2 pm tolerance is not natural; its rows are posed for the edge.
- **Default ε, N1: plausibly natural (unsure).** A "vertical" wall typed to 7 digits or from float32 data is ~6e-8 m off over 1 m: 60ε, a cone, apex at r·L/δ ≈ 1.7e7 m > R. Main builds it; the reach refuses it.
- **Default ε, N3: narrow but plausible (unsure).** Not in band of a line and past R needs chord ≥ 0.45 m and radius in [2.53e6 m, c²/(8Kε)]: nearly flat imported faces sent as huge-radius cylinders.
- **Default ε, N2: not natural (likely).** A file naming a plane origin 2,500 km off.

## Which bodies answer differently (final state B against approved A)

Default ε: the sweep kink row, the 1 m/50 nm arc, noisy revolves and far-anchored planes build under B, refuse under A. Least ε: the topo frustum, the three slab rows and the 5 km mirror build under B; a pair closed form through the mirror's centre refuses at that operation under both. Still refused under B: only readings needing a far point *as a point*.

## Addendum 1 (the implementer's f64-against-Interval figures), folded in

- **They agree with mine in shape.** Rounding grows linearly in the stored length: about 1u·L for the plane, and about 10u·L as an *enclosure width* for the cone and the arc. Mine are true errors (about 2u·L worst), which explains the factor between us. Neither set changes the recommendation.
- **"× floor" is the wrong yardstick (sure).** The floor is the budget at D. A reading at length L is budgeted 32u·L, so 357 floors is not a breach in the rule's own terms. What matters is × band, and the reach is exactly where that budget meets the band.
- **"Can land on the wrong side" overstates it (sure).** Under the floor's definition, a wrong side is a truth within ε read past Kε, or the reverse. That needs an error of a whole band. At 0.49 band the error can only move a reading into or out of the band (a refusal, or a decision near Kε). By enclosure width, N1 and N3 reach one band only at about 8e6–1.2e7 m at default ε, roughly 3–5R; by true error, further out. So no named row is decided wrong on main or under cut B. The ask is the line past which the *promise* stops holding, and it guards the few-R region beyond it.
- **N2 (sure).** A plane at 5.33 km reads at 0.22 band, and incidence stays under the floor to about 20 km. This confirms that a plane's origin is gauge, not a rounding hazard for incidence. It strengthens the re-anchor-at-mint final state. In the interim, keeping or dropping the ask (cut B) for planes costs nothing natural either way. I lean to keeping it until step 1, so that one rule holds for every carrier.
- **Cut B for apexes (lean no).** It would leave cones read bare past the reach, with no promise. That is main's state today and is sound at the named rows, but the README would then promise what nothing holds. Better to keep the ask and send the natural classes (N1 and N3 at default ε) to Ev with the holds' order. Alternatively, land the floor after step 2.

## Ratified text

- **Stored lengths (approved on PR 9580, agent-written; Ev approved the plan, not the wording).** It holds in substance: "unless it is held about a point of the piece it serves" covers B. I would turn it principle-first, so that holding is the rule and refusal the backstop. Suggested wording: "A carrier is held about a point of the piece it serves wherever a length it would store runs past the reach; one that still stores such a length is refused, typed as past the run's reach." The PR body's own line ("Kept as the exception ... until a model needs it") is the stance that B reverses.
- **Re-posing.** "A construction whose centre runs off at a pose it can reach holds the arc" is today written for conics. It should name every carrier with a derived far datum, and point at the reach as the measure of "runs off". Then the two bullets state one rule, not two. Both changes are changes to ratified text, so they wait for Ev.

## Alternatives that lose

- **A, permanent door refusal:** refuses removable quotients (against Re-posing) and plausibly natural bodies at default ε; simplest and easiest to reverse.
- **C, far carriers read at `Interval`, decided on the enclosure:** sound, but a second arithmetic or a per-carrier branch at every reader, against "computed as if exact".
- **D, error-free re-anchoring per reading:** the same derivation scattered over every reader; B does it once at mint.

## What I could not check

- Like the implementer, I have not classified every apex reader for a lever charge.
- The cost estimates (850 cone sites, 3,200 circle-family sites) are taken from the brief unchecked. Step 3's XL size may change feasibility, but not the ranking.
- I did not check the CONICAL_SURFACE reader beyond its existence. The naturalness calls are judgement, not counted from a corpus.
