## For Ev

**Recommendation.** The two designers agree on the final state and on the sentences, apart from one wording point inside a parenthesis, given below.

- **The admission floor is 32 unit roundoffs of the box's diagonal**, 1.23e-11 m. The least admitted tolerance at K = 10 rises from 2.0e-13 m to 1.37e-12 m.
- **The 32 is a distance.** It is how far a posed reading's f64 value may stand from its exact value, as a count of unit roundoffs of the reading's longest length.
- **It is a budget, chosen, not derived.**
- **Every decision reads plain f64**: no rounding allowance at any site, no branch, no second arithmetic.
- **A reading is inside the rule by its form, checked by a test.** The test evaluates the same formula in interval arithmetic on inputs a diagonal apart. It holds the f64 value within the floor of both ends of the enclosure. A reading that fails is re-posed.
- **A surface that stores a length past the run's reach is refused** where the session box is asked. The other way out is to store it about a point of the piece it serves.
- **Main's per-site allowance stays until this lands.**

Confidence: likely; sure that the length must be the diagonal.

**Terms.**
- u is the unit roundoff, 2⁻⁵³: the relative error of one f64 operation.
- The diagonal D = 2√3 km ≈ 3,464 m: the farthest apart two points of the session box can be (every coordinate within ±1 km).
- Headroom (K−1)ε is the zone between "the same" (within ε) and "apart" (beyond Kε). A run is admitted only where the headroom is at least the floor.
- The rounding reach is headroom ÷ (32·u): the longest length whose rounding still fits the headroom.
- A posed reading is defined in the first sentence below.

**Why the floor moves (sure).** Today's floor is 16·u times the box's half-width (1 km). Lengths between in-box points reach the diagonal. A well-conditioned sphere–torus gap reading takes about 12 roundings at that size, and it was demonstrated deciding wrongly at the current least ε. The constant is agent text, which you approved in passing. Your principle ("nicely conditioned, then treat values as reals") stands.

**The sentences for `crates/geom-core/README.md`, "Float rounding":**

> - **The run's admission rule** (`Tolerance`). A *posed reading* is a straight run of sums, differences, products and square roots of lengths and of pure numbers no larger than one, dividing by nothing that can vanish. Its `f64` value is held to stand within 32 unit roundoffs of its longest length from its exact value. The *admission floor* (`ADMISSION_FLOOR`, `32 · u · D`) is that distance at the session box's diagonal `D` (`2√3` times the box), the farthest two in-box points stand apart. The *headroom* is `(K − 1)·ε`, the room between "the same point" (within ε) and "definitely apart" (beyond Kε). A run is admitted only where ε is at least ε_min(K), the larger of the admission floor over K's headroom and a coordinate's spacing at the box edge, `u · box`. The rule holds a reading against the numbers it reads: no posed reading is decided on the wrong side of the band. It does not hold that a coincidence is decided: where ε is under a reading's rounding at the geometry's own size, a coincidence can read in the band, and is refused. A reading is inside the rule by its form; its family's test reads the same generic formula at `Interval` on inputs a diagonal apart and holds the `f64` value within the floor of both ends of the enclosure. A reading outside it is re-posed. This is the one statement about rounding, and no site charges it.
> - **Stored lengths.** The *rounding reach* `(K − 1)·ε / (32 · u)` is the longest length a posed reading carries within the headroom; a run is admitted exactly where it is at least `D`. Where the session box is asked of a piece, every length its carrier stores (a radius; a stored point's distance from the box's centre, whether a centre, an apex or a point of an axis) is asked against the reach. A carrier storing a longer one is refused typed as past the run's reach, unless it is held about a point of the piece it serves.

The parenthesis in the second bullet adds "a point of an axis". A cylinder or cone is stored with a point on its axis, and a far one rounds every reading on it just as a far centre does. This is wording, not a ruling.

**What the rule does not promise (for you to see).** It never decides a reading on the wrong side of the band. But near the least tolerance, a coincidence the kernel itself built may fall in the band and be refused as the kernel's limit. Reviewers measured one such case: a stored fillet end at r = 1 km standing 2.2ε off its own circle at ε = 1e-12. So the promise is "never wrong, sometimes refused at the tightest tolerances", not "always decided".

**What comes to you.**
1. **The class the reach check newly refuses, counted before it lands.** These are faces whose surface stores a radius or a point farther than the reach:
 - about 2,500 km at ε = 1 nm;
 - the diagonal at the least ε.

 One test body is known: a cone wedge with its apex about 10,000 km away, refused below ε of about 4e-9. Main builds some such bodies today.
2. **A row of its own, not a ruling now: what holds a stored number to the construction that made it.** Today this holds with room: at the least ε, "apart" begins at about 36 unit roundoffs of the diagonal, against about 24 for a construction plus its reading. The fillet end is that row's first case.
3. **Told, not asked.** The tightest test row (ε = 1e-12) falls below the new least ε and moves to it. Had it run there, the wrong answer that started this would have shown.

**What follows for the work in flight.** Main's ten sites keep their allowance until the floor and the reach check land. Sites that read a radius go after the reach check. PRs 9005, 9006, 9008, 9015 and 9016 need nothing redone; their plain readings take test rows.

## For the orchestrator

1. **What moved me.** The other designer measured the f64 value against the farther end of the kernel's style of enclosure at 21.9 u·D on 60,000 poses. That reading's first-order count is 12.2. So the tree's own instrument cannot check a 16-per-chain definition. A sentence defining the floor by a count that no guard can check would repeat the hand count that failed. I take the distance definition, which was my round-2 position, and drop `CHAIN_ROUNDINGS`.
2. **My two-chain argument: what stands and what does not.**
 - It stands as a fact about stored data: a mint plus its read must fit the headroom, or the kernel can call its own construction off its curve. It holds today with room (about 24 against about 36 u·D at the least ε).
 - It is not answered as refuted. It is moved, rightly, to the row on stored data. Sentence [2] tells Ev what the rule does not promise.
 - It no longer belongs in the definition of the floor.
3. **The bullets.** I sign the other designer's round-3 bullets as written, edits [1] and [2] included, with one change in the second bullet's parenthesis: "a stored centre's or apex's distance" becomes "a stored point's distance … whether a centre, an apex or a point of an axis". Edit [1] fixes a real contradiction in my round-2 text: "lengths no longer than the diagonal" against a reach that admits longer stored radii.
4. **My round-3 wording point is not met as it stands.** The signed bullet names a centre and an apex only. A carrier stored with a far axis point (a cylinder or cone origin far along its axis) would pass unasked. The fix is the parenthesis above. I keep "from the box's centre": at the least ε the reach is D, which exceeds any in-box point's distance from the centre (√3 km), so it is equivalent to "from the box" and simpler to state.
5. **Agreed with the other designer, and owed:**
 - if the first guard row in the crate comes in above about 28 u·D, the 32 wants another look before the constant lands;
 - `SHORT_CHAIN_ULPS` wants a name that says it is a distance budget;
 - the Re-posing bullet's formula for the reach follows the second bullet;
 - the count of bodies the reach check refuses, and which box doors hold a `Tol`, are both owed.
6. **What I ran.** Nothing new this round. My earlier scripts are in `/root/.local/share/cad-work/designer-floor-365001f8A/scratch/`. I read only the file named. Nothing is running.
