(designer A, reach-lengths fork) Report follows in full.

# Reach lengths: designer A

## Recommendation (likely)

**In the final state the floor owes these carriers a re-minting, not a refusal.** Every analytic carrier whose far length is a *derived* datum (a plane's or line's origin, a cone's apex, a circle's, sphere's, cylinder's or torus's centre) is minted about a point of the piece it serves. The far datum is derived wherever a reader needs it, and never stored. The door refusal stays as the backstop for a carrier that no construction holds locally. A reading that truly needs the far point *as a point* (a closed form through a far centre or apex) refuses at that reading, typed, under the Re-posing bullet's existing clause: "the pose's band also reaches as far as the quotient's lever passes the run's rounding reach". It is not refused at the door.

The reason is that the tree already has this principle, and the refusal contradicts it. Re-posing (geom-core README, "Float rounding") says: "A stored form that loses digits is re-minted in a well-conditioned form ... a construction whose centre runs off at a pose it can reach holds the arc". An ellipse already does this (`Held::Arc`, which lists only its anchor in `StoredLengths`). An apex is `axis point − r/slope`, and a centre is `point + normal/κ`. Each is a quotient by a quantity that vanishes at a pose the construction can reach (the cylinder pose, the flat pose). Per the README, a quotient that a re-posing removes is re-posed, and only an irremovable one widens the band. Refusing such a carrier at the door treats a removable quotient as irremovable.

**Sequencing (likely).** The floor unit lands now with the door refusal, as approved. It is the only thing that makes the promise ("no posed reading is decided on the wrong side of the band") true for bare readings. The holds then land class by class, and each lifts its own refusal:
1. Planes and lines, re-anchored at mint (M). This removes N2 entirely.
2. Cones held as (axis point at the piece, radius there, slope), STEP's own form (L–XL). This lifts N1.
3. Circles, spheres, cylinders and tori held about the arc, as the ellipse already is (XL). This lifts N3.

Between the floor unit and step 3, N1 and N3 refuse at default ε. I judge both *plausibly natural* (below), so under Ev's PR 9580 condition they go back to Ev with this order attached. The other order waits to land the floor until steps 1–2 are done. It removes the natural-looking N1 refusals from the interim and costs nothing in soundness, because the charges still stand (premise 1).

## Premise check

1. **The brief says PR 9580 makes every rounding site bare. That is false (sure).** The branch keeps main's charges. The count of `rounding_charge(`/`direction_rounding(`/`charge(` in `crates/` is 169 on main and 170 on the branch. BODY.md says "the ten charged sites keep main's charge, which is not this unit's". The lever-scaled charges are unchanged on both: `one_foot/rows.rs` (SHORT_CHAIN_ULPS·u·lever) and `exact_rows.rs`. A far carrier's reading that is charged by its own terms widens its margin and refuses in band, both on main and on the branch. The reach refusal is *needed* only once a unit strips a charge from a reading that can take a far carrier. Until then it is a guard ahead of need.
2. **The question is one level down (likely).** The issue is evidence of "a value stored that should be derived": carriers store far, ill-conditioned data (the apex, centre or origin) where the user's piece is near. What the floor owes is settled by the carrier's form, not by the floor.
3. **Your red note misreads the message (sure).** "Longer by 1.47e6 m than ... 2.533e6 m" says the apex is about 4.0e6 m out, which matches the row. The message is right.

## What the reach guards (measured)

In the bare `f64` reading near the piece, every input is in the box except the one stored far length L. I measured three readings against 80-digit exact arithmetic, with random axes and points within 5ε of the surface (Python script in my scratchpad). Each figure is the worst error over 1,500 trials, in units of ε:

| reading | L = R | 4R | 16R |
|---|---|---|---|
| plane `n·(p−o)`, far origin, default / least | 0.32 / 0.30 | 1.27 / 1.10 | 4.6 / 5.2 |
| sphere `abs(p−c)−r`, far centre | 0.54 / 0.45 | 2.3 / 2.0 | 8.4 / 6.7 |
| cone `rad·cosα − h·sinα`, far apex, r = 1 | 0.30 / 0.28 | 1.2 / 1.2 | 5.6 / 4.5 |

- The error is about 2u·L, linear in L, and does not depend on the representation's quantum. The stored carrier is exact; *reading* it rounds at the far length. A wrong side needs 9ε (the headroom at K = 10). For these short readings that is reached at about 16–30R. For the longest posed reading (the sphere–torus gap, measured at 12u on PR 9580), the room is 32/12, about 2.7R. That figure is inferred, not measured here.
- So 32u·L is the right *guarantee* line for the class (sure). No named row is decided wrong today: the N1 kink row at 1.6R reads within about 0.5ε. The guard matters for long readings past about 2.7R and for the promise as stated.
- Held about a point of the piece, every reading's longest length is in the box, and the class is gone. A huge radius held on the arc is read only in posed products such as `−2R·sin²(t/2)`, whose rounding is relative to the small term. This is why `Held::Arc` lists only its anchor, and it is right.

## Per class

- **N2, planes and lines (sure).** The origin is gauge: no reading needs it, only the (u, v) or t parameter. Re-anchor it at mint to a point of the piece (its foot), before pcurves. Compute the foot so that the plane does not move by u·L: either error-free once at mint, or held at `Interval` and refused if wider than ε. Under plain `f64` at 5.3 km and least ε, the foot is off the plane by about 1ε. After this the class cannot arise from any construction, and a file's far origin is re-minted, not refused. Refusal is never owed. `[geom-brep.face-anchored.datum]` already slides datums at read time. Re-minting at mint makes that slide unnecessary for planes, and that rule should then be revisited.
- **N1, cones (likely).** The apex is `p − r/slope`. Storing it is the stored form that "loses digits" at the cylinder pose. Holding the cone as (axis point at the piece, radius there, slope) removes the far length. Apex readers (rulings, apex vertex, mesh fans) are needed only where the piece reaches the apex, which is in the box. The section closed forms through the apex derive it, and refuse at the reading when its lever passes R. Snapping to a cylinder is not an option: the wall is 60–150ε off parallel, past Kε, so it is a cone.
- **N3, circles, spheres, cylinders and tori (likely).** Same argument, with κ = 1/R and the flat pose. Hold about the arc as the ellipse is held. Closed forms reading the centre as a point (sphere–torus gap, coaxial tube, cone–sphere, pair sections) derive it, and refuse at the reading past R. This is the one place a valid body still refuses in the final state, at an operation and not at the body. Example: at least ε, a Boolean of the 5 km mirror against a torus.

## Natural or not (the Ev condition)

- **Least ε (1.37e-12 m): nothing natural (likely).** Sub-2 pm tolerance is not a natural setting, and the rows there (10 km frustum, 5 km slab anchors, 5 km mirror) are posed for the edge.
- **Default ε, N1: plausibly natural (unsure).** A "vertical" profile wall entered with 7 significant digits, or from float32 data, is about 6e-8 m off over 1 m. That is 60ε, past Kε, so it is a cone, with its apex at r·L/δ ≈ 1.7e7 m > R = 2.53e6 m. Main builds it; the reach refuses it.
- **Default ε, N3: narrow but plausible (unsure).** A refused arc that is not in band of a line needs a chord of at least 0.45 m and a radius between 2.53e6 m and c²/(8Kε). Nearly flat imported faces, sent as cylinders of enormous radius over metres of span, fall in this window.
- **Default ε, N2: not natural (likely).** It needs a file to name a plane origin 2,500 km away.

## Which bodies answer differently (final state B against approved A)

- **Default ε:** the sweep kink row, the 1 m/50 nm arc, a noisy revolve and a far-anchored plane build under B and refuse under A.
- **Least ε:** the topo frustum (10 km apex), the three slab rows and the 5 km mirror build under B. A pair closed form through the mirror's centre refuses at that operation under both.
- **Still refused under B:** only readings that need a far point *as a point*, and any carrier that arrives without a local mint (none should remain).

## Ratified text

- **Stored lengths (approved on PR 9580, agent-written; Ev approved the plan, not the wording).** It holds in substance: "unless it is held about a point of the piece it serves" covers B. I would turn it principle-first, so that holding is the rule and refusal the backstop. Suggested wording: "A carrier is held about a point of the piece it serves wherever a length it would store runs past the reach; one that still stores such a length is refused, typed as past the run's reach." The PR body's own line ("Kept as the exception ... until a model needs it") is the stance that B reverses.
- **Re-posing.** "A construction whose centre runs off at a pose it can reach holds the arc" is today written for conics. It should name every carrier with a derived far datum, and point at the reach as the measure of "runs off". Then the two bullets state one rule, not two. Both changes are changes to ratified text, so they wait for Ev.

## Alternatives that lose

- **A, a permanent door refusal.** It refuses removable quotients (against Re-posing) and plausibly natural bodies at default ε. It is simplest, and easiest to reverse.
- **C, reading far carriers at `Interval` and deciding on the enclosure.** It is sound, but every reader then has a second arithmetic or a branch per carrier, against "computed as if exact".
- **D, re-anchoring per reading (error-free, at read time).** It makes the same derivation at every reader, which is an error-free transformation scattered across sites. B does it once at mint.

## What I could not check

- I did not check whether every reading of a far carrier on the branch is charged. Premise 1 rests on the unchanged charge sites, not on a census.
- The cost estimates (850 cone sites, 3,200 circle-family sites) are taken from the brief unchecked. Step 3's XL size may change feasibility, but not the ranking.
- I did not check the CONICAL_SURFACE reader beyond its existence. The naturalness calls are judgement, not counted from a corpus.
