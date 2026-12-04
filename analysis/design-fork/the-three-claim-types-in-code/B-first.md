## For Ev

**Recommendation (likely).** Put the three claims in `geom_brep`, beside the consumed extent, and give each exactly one way to be made.

- **`AllZero` and `AllNonzero` come from one door.** A cover-holding extent builds an *enclosure*: the datum read at the site the extent picks, plus a swing that the door works out itself from the tilt and the cover's far distance from the line the tilt turns about. The enclosure decides once and gives `AllZero`, `AllNonzero`, or in band.
- **`SomeNonzero` comes from a *known point*, read where it stands.** A known point is a typed point minted only from the body's record. Its stand-off from the other carrier is decided past the band; `AllNonzero::at(known point)` is the only conversion.
- **Every other deciding door mints nothing.** The levered margins, the both-bounds doors, and `decide_across` given a rounding charge return the plain `Sign` they return today. That `Sign` is the "proves none" reading, and the later units' job is to make every consumer that acts over an extent ask for a claim instead.
- **The both-bounds families retire in the final state** (`LeverBounds`, `ReachBounds`). Their bound from below was a stand-in for known points, and their bound from above for the cover.

**Premise check.**
1. The text already says the consumed extent is "one type" (`geom_brep::Reach`) that "holds its region as a cover". The code has eight shapes of it: `Reach` (with `Measured` and `Face` arms that hold lengths, not covers), `ExtentBall`, `ConsumedExtent`, `PairExtent`, `FaceReach`, `ScopeRegion`, `LeverBounds`, `ReachBounds`. Most hold a lever, not a cover. Questions 1 and 3 both come from that. Giving the claims a cover to hold is the same work as making the extent the one cover-holding type the text describes (sure).
2. `decide_across` is not the unsound door. Its far row is a bound from above and its floor a bound from below over whatever its swing encloses (sure). What is unsound is a bare product (tilt × lever) decided as a definite sign, and a swing nobody checked against a cover. That is why `decide_across` can stay the arithmetic, with the claim minted one level up (likely).
3. Four `decide_across` callers hand it a rounding charge or a slack (`ST_GAP`, `APEX_ON_TORUS`, the join's arc clear and `off_conic_slack`). That is one number's uncertainty, not an extent. Their answer is that number's band verdict, a `Sign`, as the bullet's "at one point the claims are the band's Zero and definite sign" already says. The spiric regime in `geom` is minted where the curve is made, which is a selection, so it mints no claim either (likely).

**The final state.**

- **Where they live: `geom_brep`, concrete over the one extent, no generic parameter (likely).**
  - `geom-core` keeps the arithmetic (`decide_across`, `Margin`, `Lever`, `Sign`).
  - The alternative is the claims in `geom-core`, generic over an `Extent` trait implemented by the cover types above it. That needs one sentence per implementing type (the README's rule for generic code) and keeps eight extent shapes alive. Rejected.
  - Only `Ball` and `Region` arms hold a cover. `Measured` (a carrier's radius) and `Face` (three lengths) cannot back an All claim: they retire, or their readings mint none.
- **Enclosure door (likely).** `reach.enclose(site_rule, datum_at, tilt)`:
  - The extent chooses the site, per the bullet: a form-fixed point, or the middle of the window along an axis. The caller supplies the datum reading as a function of the site.
  - The door, not the caller, computes swing = |tilt| × the cover's far distance from the turn's line through the site (`Cover::distance_range(Site::Line)` already reads this). So the length is never handed in, which is exactly the gap `decide_across`'s doc names ("it is handed a length, not how the length was made").
  - `decide` returns `Across::{Zero(AllZero), Nonzero(AllNonzero)}`, or `Indeterminate` (in band). It reuses `decide_across_reported`'s arithmetic, so the first unit moves no decision.
  - Only first-order tilt is admitted. `Margin::sagitta` (κL²/2) is a bound from *below* on a circle's sagitta (r − √(r² − L²) ≥ L²/2r), not from above, so it cannot back `AllZero` (sure on the inequality; whether it ever bites, unsure).
- **Each All claim holds its extent and its floor or ceiling margin.** It offers `stands_over(&part) -> bool`. That method is what earns holding the cover: a claim proved over a corner's arm and used along a whole ruling (the cut-ruling graze in the row) then fails the check instead of passing silently.
- **`KnownPoint` (likely).** Minted only by named constructors from the record:
  - a vertex's stored point;
  - a carrier evaluated at a parameter inside an edge's span (midpoints, samples, a point straight out of a corner along a line edge).
  A tree gate counts every minting site, like `lever-sources.sh` does for levers. Rust cannot stop topo from presenting an arbitrary point as a vertex, so the gate is the backstop (sure that types alone can't close it). A vertex is a face point only to within ε, which fits inside the band's headroom (K − 1)ε (likely).
- **`SomeNonzero` (likely).**
  - Fields: its known point, its side, and a bound from below on that point's stand-off.
  - Minted by `SomeNonzero::read(point, against, band)`, which reads the other carrier's own signed distance at the point (closed form for plane, sphere, cylinder, cone and torus). The levered form ("datum at the line plus the tilt times a length") is kept only as the bullet's squarely-across case, a straight line out of a corner or a plane face against a plane through a line edge of it.
  - Also minted by `AllNonzero::at(point)`, which returns `None` where the cover does not hold the point.
  - `carrier_pair::torus_pair_witnessed` then keeps the point and side it drops today.
- **What the doors return.** Enclosure door: All claims. Point door: `SomeNonzero`. Every other door (`Margin::levered*`, `decide_levered`, `decide_agreed`, `decide_at_lever`, `decide_at_reach`, `gate_at_reach`, `decide_past_a_zero`): `Sign` / `Decided`, as today. No fourth "unproved" type: nothing breaks without one (likely). The face-pair door tries the enclosure, then its known points, and answers `One(AllZero)`, `Two(SomeNonzero)` or in band.

**Worked example (the row's hinged slab).** A face 100 long, 1 deep, hinged on its long side, the other plane turned 0.5ε per unit of depth.
- Today the plane-pair reading levers the tilt at the 50 reach and reads Apart, a false definite sign.
- Under this design the site is the face's middle, with datum 0.25ε. The far distance from the hinge-parallel line through the site is 0.5, so the swing is 0.25ε. The far row is 0.5ε, Zero: `AllZero`, which is the true answer.
- With the line-free bound (far distance from the site, about 50) the far row would be about 25ε, in band, and the vertices' stand-offs (0 and 0.5ε) prove no `SomeNonzero`. The result is in band and refused, not a false Apart.
- So the line bound is what turns the probes from refusals into answers. The direction n_A × n_B is uncertain by about u / sin θ, so its error in the swing is about u × far, below the admission floor (likely).

**Ratified text I would change** (the bullet is Ev's, `60558ec724` and PRs 7948 / 8214).
1. "`SomeNonzero` [holds] its point and that point's stand-off" becomes "its point and a bound from below on that point's stand-off". Otherwise "`AllNonzero` proves `SomeNonzero` at any known point" cannot be typed: an All claim knows a floor, not the point's value. The alternative is to drop the conversion and re-read the point, but that read can land in band at the edge of rounding (likely).
2. Say what a known point is: "a point read off the record (a vertex, a point of an edge's carrier inside its span), never one a caller computes" (likely).
3. "The tilt times the cover's far distance from that site … is the half-width" becomes "from the line the tilt turns about (which the far distance from the site bounds)". This is sound under the bullet's own preceding sentence, and is what lets the row's probes answer (likely).
4. "The consumed extent … is one type": keep it, and have it govern. `Reach::Measured`, `Reach::Face`, `ConsumedExtent`, `PairExtent` and `FaceReach` become constructors of it or go. The lever bullet's reading "at both bounds" (`LeverBounds`) is superseded by the point and cover pair (likely).

**Reversibility.** The claim types are additive. Retiring the both-bounds families is the step that is costly to undo, and it is the later units', not the first's.

**Depends on units in flight.**
- Turn-lever (PR 7262): its `ReachBounds` below should carry the points it reads, not their distance. If it lands with lengths, a later unit swaps them.
- Sector-departure (PR 7942) reshapes `LeverBounds`, which this design retires. Its corners mint `SomeNonzero` through the span-point constructor on a line edge.
- Verdict-use: `PairVerdict`'s arms hold `AllZero` and `SomeNonzero`.

## For the orchestrator

- **Assumptions and branch reads.**
  - `origin/oneround/verdict-use` is not in the clone; I assumed its `PairVerdict<T>` can take claim types in its arms.
  - Turn-lever's `geom_brep::reach` I read only at the level of its docs and signatures (its `extent.rs` diff is −735/+50).
- **Not checked.**
  - Whether every analytic carrier has a closed-form signed distance usable by `SomeNonzero::read` (the torus has one, `torus_distance`).
  - NURBS carriers (S10) have none. They keep the squarely-across levered form, or mint nothing.
- **Site facts, checked.** Fact 4 (one door, two lengths; covers all above `geom-core`) and fact 5 (the four rounding / slack callers, read at their call lines) hold. `ConsumedExtent` (`geom_brep::carrier_eq`) is a ninth extent shape that the brief's list misses.
- **First unit's scope, as I would cut it** (no decision moves):
  - `Across` / `AllZero` / `AllNonzero` / `SomeNonzero` / `KnownPoint` in `geom_brep`;
  - `Reach::enclose` over the `Ball` / `Region` arms, wrapping `decide_across_reported`;
  - the gate script for `KnownPoint` constructors.
  The line-based swing changes decisions, so it belongs to a later unit, not the first.
- **Possible defect, off the question (unsure it bites).** `Margin::sagitta` read as a bound from above (a Zero at κL²/2 acted on as every point Zero) under-bounds a circle's sagitta by up to 2×. It belongs to the osculation sites (S4 `apply_rule_a`) as an issue file, if a reviewer confirms that any Zero arm is acted on.
- **Ev ruling needed on text changes 1–3** (the `SomeNonzero` payload, what a known point is, the line bound). Change 4 enforces the existing clause and needs no ruling.
- **Claims carry no tag for the function they are about** (the stand-off from which carrier). A claim about one pair could be handed to a consumer of another. I lean against a phantom tag (unsure); a second designer may weigh it.
