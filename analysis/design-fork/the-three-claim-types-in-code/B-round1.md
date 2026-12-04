I move to the other report on points 1, 2, 3 and 5, accept its sentence on point 4 reworded, and answer point 6 without reopening a name. I hold only on extent-shape consolidation (as a separate change, not this work's) and the sagitta finding.

**1. Who makes a point known: I move to the reach holding its points.** The tree already places points that way. `BoundaryStations::of_boundary` takes each edge's carrier and span and reads the ends and middle itself, plus any lone vertices. If the reach is built from the same edges as its cover, cover and points cannot disagree. My `KnownPoint` with public named constructors lets a point travel to a claim over another reach. Theirs stops that by construction, and `AllNonzero::at` then needs no run-time containment check. One correction to their claim: the trust does not vanish, it moves to the constructor's inputs. Topo still says which edges bound the face and supplies the lone vertex points, the same trust the cover carries. My count gate shrinks to those lone-vertex inputs.

**2. What the All mint takes: I move to their primary form and withdraw my line-lever text change.** I read `Cover::range_along` and `distance_range` (which takes `Site::{Point, Line}`). The cover's own range along a plane's normal *is* a bound on the stand-off over the cover: no tilt, no site, no line. It answers the hinged slab without a new sentence, given a tight cover (`face_cover_in` tightness is unread by either of us; a loose cover refuses, it never lies). Their second form, datum plus tilts with the door computing each far distance, is my enclosure. Its residual trust in the caller's model is the same as `coincident_over_extent`'s today (read: it decides an upper bound from `reading(c1, c2, extent.reach)`). We agree the door, never the caller, makes every length.

**3. The extent's shapes: I move.** For the claims, refusing `Measured` and `Face` by type is enough. Folding `ConsumedExtent`, `PairExtent` and `FaceReach` into `Reach` is a good change but not needed for a correct claim. It is already filed (`work/boxes/reach-readme-says-no-vouched-length-...`, `work/oneround/reach-lever-from-reads-no-pivot-...`). I drop it from this recommendation.

**4. What a reading that proves none is called: I accept the sentence, reworded.** The disposition shows about half the tail and a third of the section classifiers are "(f) not a claim", so a sentence naming what they are earns its place. But the top-ranked harms (`splitting::join::line_pairs`, `ruled_parallel`'s `TiltedEllipse`, `pn_apex_section`) are poses whose arm builds geometry over the extent. "It licenses a division" is too narrow. I would word it: "a tilt times a lever, decided on its own, is a pose of two carriers at that scale. It chooses a formula and states nothing about the extent's points, so a door that builds over the extent on its arm needs a claim as well."

**5. `SomeNonzero`'s mint: I move to `claim::some` over the reach's own points**, returning the farthest past the band on each side. It needs no chosen point, it keeps point and side (fixing `torus_pair_witnessed`), and it is the direct read the row's ranked sites (1, 10) say they already hold. I also drop my squarely-across levered form: with a line-with-normal `Against`, a corner's point is read directly, so the levered form has no remaining use.

**6. A reach with no known point: answered without reopening a name (likely).** A face with no boundary (a whole sphere, a whole torus) is its whole carrier, so every carrier point is a face point. The bounded-carrier constructor can let `claim::some` place the carrier's own extreme of the stand-off against `against` (sphere against plane: centre ± r·n; concentric pairs: any point). That point is known by the same rule: placed by the reach's construction from the geometry consumed. So `Two(SomeNonzero)` always has a point, and admitting `AllNonzero` beside it in the face-pair answer is not needed.

**7. The four raised items:**
- **`Margin::sagitta`:** I hold. r − √(r² − L²) ≥ L²/2r, so κL²/2 bounds the true sagitta from below, and a Zero at it is no `AllZero`.
- **`PairVerdict` stops being `Copy`:** confirmed (`carrier_pair/verdict.rs`: `#[derive(Clone, Copy, Debug, PartialEq)]`). Verdicts are stored (tables, census), so I lean to the claim holding a shared reach (`Arc<Reach<T>>`) over a borrow (unsure).
- **More callers pass a rounding charge:** confirmed by reading. `pair_section::cones::read_across` says "a length `datum` across its rounding `swing`". `pn_apex_section` passes `Margin::levered(discr, extent).value()` as the datum: a class-(d) number inside an (a)/(b) door, the disposition's rank 3.
- **Line-with-normal `Against`:** agreed; corners need it.

**8. First unit:** the union, every piece built and no call site moved:
- the three claim types, `Known`, and `Against` (plane, line-with-normal, the analytic surfaces);
- `Reach` reshaped to hold its points (a shape change at its constructors, about 36 by their grep, no decision);
- `claim::all` (both forms, through `decide_across_reported`), `claim::some`, `AllNonzero::at`, and `over`;
- `torus_distance` moved into `geom_brep`, and a true distance in place of the linearized `implicit_residual` for `some`;
- the lone-vertex input gate.

**Wrong or overstated in the other report:** only the "cannot make one" point in 1. Its facts I checked hold: `read_across`, `pn_apex_section`, `Copy`, `BoundaryStations`, `coincident_over_extent`.

## For Ev

**Recommendation (likely).** Put the three claims in a new module `geom_brep::claim`, as concrete types with private fields. They are made in two places only:
- `claim::all(reach, against, band)` returns `AllZero`, `AllNonzero`, or a refusal in band.
- `claim::some(reach, against, band)` returns `SomeNonzero` on each side where one exists.

`reach` is the consumed extent and `against` is the other carrier it is held against. No door that is handed a length, a lever or a `Margin` makes a claim.

**Terms.**
- *Stand-off*: a point's distance from the other carrier.
- *Cover*: the region the extent is read as.
- *Pose*: a decision about two carriers at a scale (parallel, coaxial, tangent).

**What each part is.**
- **Known points.** The reach holds them, placed only by its own constructors from the geometry it consumes: a vertex, an edge's ends and middle, samples inside an edge's span, a point straight along a line edge out of a corner. A face with no boundary is its whole carrier, so there the carrier's own farthest point is placed. No public constructor exists, so a caller cannot vouch for a point; it can only say which edges bound the face, as it already does for the cover.
- **All claims.** They hold the reach (shared, so stored verdicts stay cheap) and the decided margin. They are proved by a bound over the cover, computed by the door: the cover's own range of the stand-off against a plane, or, for curved pairs, a datum plus tilts, each times the cover's far distance from the site its turn passes through. A claim is used over a part only through `over(part)`, which checks that the cover holds it.
- **`SomeNonzero`.** It holds a known point, its side, and what decided it past the band: the stand-off read there, or the floor of an `AllNonzero` whose reach holds that point. `AllNonzero::at(point)` takes only the reach's own points.
- **A reading that proves none.** It stays a `Sign`, as today. That covers `decide_across` (a two-sided decision of one number across its rounding), `Margin::levered` and `sagitta`, and the both-bounds doors (`LeverBounds`, `ReachBounds`). Verdicts about an extent hold claims, so a `Sign` cannot be put in one. The both-bounds doors are replaced at each site that acts on an extent: their bound from above becomes `claim::all`, their bound from below the points it came from.

**Worked example (the row's strip and tool).** A tool face 80 × 0.6 lies on a strip, turned 0.5ε per unit of depth about the strip's side.
- Today the turn is levered at about 50 and reads Apart, so union refuses.
- Here the tool's cover against the strip's plane reads [0, 0.3ε], so `AllZero` and the operation answers.
- Ten times the turn: a far vertex stands past the band, giving `Two(SomeNonzero)` at that vertex, with its side.

**Changes to the approved text, all in the consumed-extent bullet:**
1. **Still proposed.** `SomeNonzero` holds its point and what decides its stand-off past the band (the stand-off read there, or an `AllNonzero` floor), not "that point's stand-off". Without this the approved conversion cannot be written.
2. **Proposed (new).** A reach holds the points known on it, which only its construction places. The session-box bullet already reads a region "from inside off points known to lie on it".
3. **Proposed (new).** A tilt times a lever decided on its own is a pose of two carriers at that scale. It chooses a formula and states nothing about the extent's points, so a door that builds over the extent on its arm needs a claim as well.
4. **Withdrawn:** my earlier change levering a tilt from its line rather than its site. The cover's own stand-off range does the same work under the present text.

**Confidence.**
- Recommendation: likely.
- Every reach can hold a point, including a face with no boundary: likely.
- Cover ranges are tight enough for a true `AllZero` on a face: unsure, unread. Where they are loose the result is a refusal, never a false claim.

## For the orchestrator

- **Converged** with the other report on everything except: the sagitta finding (theirs is silent on it), the claim holding `Arc<Reach>` (unsure; borrow is the alternative), and the reworded text change 3.
- **Point 6 decides whether Ev's name `Two(SomeNonzero)` stands.** My answer (the bounded-carrier constructor places the carrier's own extreme) keeps it. Check the other designer accepts that before forwarding.
- **Not checked:**
  - tightness of `face_cover_in` and `face_extent` covers;
  - `Reach`'s production constructor count (the other report's 36, by grep).
- **File in a writing lane:**
  - `pn_apex_section` passes a levered number as `decide_across`'s datum (the disposition's rank 3);
  - `Margin::sagitta` read as a bound from above, at any site that acts on its Zero.
- **Dependence on units in flight:** `sector-departure` and `turn-lever` land as they are and mint nothing; the corner and dihedral units replace their both-bounds doors. `extent.rs` is the shared point of contact with the first unit.