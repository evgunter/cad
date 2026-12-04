**P1. The half-width sentence: I withdraw my amendment.**
- Read: "A claim about every point is proved on a set that holds the extent, its cover, by any bound that holds there", and "`AllZero`: … proved by a bound from above over the cover, decided Zero."
- Those license the cover's-range bound. The tilt sentence ("So the tilt times the cover's far distance from that site, whichever it is, is the half-width…") is true and does not say "only".
- An implementer reading only the text would not reliably build the cover's range, since the tilt bound is the only one the text constructs. That belongs in the unit's row, not in the text.

**P2. The other extent shapes: not this recommendation's, but not filed either.**
- (i) Read both rows. Each covers only `Reach::Measured` and `Reach::Face`; neither names `ConsumedExtent`, `PairExtent` or `FaceReach` (grepped). "Already filed" is wrong for those three.
- (ii) Confirmed: `Reach::of_frame` has no production caller. Every `of_frame(` outside `extent.rs` is `ConicArc::of_frame` or a test, and the `oneround` row says the same.
- (iii) No false claim: the mints take only the one type. No site is stranded today. One place to watch: `GluedPairs` stores a ball-only `PairExtent` measured at rest, read mid-operation by `boolean::insert` for `tangent_locus`, where the faces cannot be read. Those rows are All-shaped, so a ball serves. A reader there that needed a point would be stranded.
- I stand with the other reply: drop the fold from this recommendation. The three shapes go when their own sites convert.

**P3. The pose sentence: I hold my withdrawal and propose an Open item instead.**
- Rank 1 (`split_join_face_line`): determined by the text. A face against a plane is a point's stand-off over the face, so it needs a claim.
- Rank 3 (`pn_apex_section`): determined in kind. Two built generators are "one or two over the reach".
- Ranks 2 and 4 (`ruled_parallel`, `cylinder_axes_parallel_reported`): not determined. The points served lie on both carriers, so the function decided is not "a point's stand-off from the other carrier". The text's test presupposes knowing which claim the class acts on.
- Rank 5: consumer not followed.
- Class (f): determined as no claim (parameter orderings, orientation picks, aperture guards). None is a stand-off used over a region.
- The reworded sentence's first half restates the text ("proves none of them", and the re-posing bullet). Its second half ("a door that builds over the extent on its arm needs a claim as well") adds an instruction. That instruction does not say a claim about which function, and it would bind every general-lane build that the re-posing bullet already lets divide on a pose's definite arm.

**P4.** "Its point and a bound from below on that point's stand-off." A spline carrier's point holds its distance from the carrier's cover, which is such a bound. It is unsigned, and the text's `SomeNonzero` promises no side.

**P5.**
- Shared or borrowed reach: the implementer's.
- The signed line form (a line with the face's normal): the implementer's, built in the first unit.
- Whether a claim names its carrier: not Ev's decision; Ev sees it under "left possible".
- `Acts::ZeroAs`: the implementer's. On `origin/oneround/turn-lever` it has two users (`bool_rim_face_opposed`, `bool_touch_sheets_part`). Both decide a cosine of two normals, which is an orientation, so they stay a `Sign` and need no claim.

## For Ev

**Recommendation (likely).** Put the three claims in a new module `geom_brep::claim`, as concrete types with private fields, made by two doors only. Each door is handed the consumed extent and what it is held against, and works out every bound itself. No door that is handed a length, a lever or a `Margin` makes a claim.

**Terms.**
- *Stand-off*: a point's distance from the other carrier.
- *Cover*: a set that holds the extent.
- *Known point*: a point of the extent read off the stored body.
- *Pose*: a decision about two carriers at a scale (parallel, coaxial, tangent).

**The design.**
- **The extent holds its known points.** Its constructors place them from the geometry it consumes:
  - a vertex;
  - an edge's carrier read inside its span;
  - for a face with no boundary, a point of its whole carrier.

  A gate pins what callers hand those constructors.
- **`claim::all`** returns `AllZero`, `AllNonzero` or an in-band refusal. It uses one of two bounds:
  - the cover's own range of the stand-off against the carrier;
  - a datum at the site the extent picks, plus a first-order tilt times the cover's far distance from that site.
- **`claim::some`** reads one known point's stand-off directly. A read over all the extent's points returns the farthest past the band on each side. There is no levered form.
- **Conversion.** `AllNonzero::at` takes only the claim's own points.
- **Use over a part.** An All claim is used over a part only through a check that its cover holds the part.
- **Everything else returns a `Sign`**, as today: `decide_across`, the levered margins, and the both-bounds doors. A verdict about an extent holds a claim, so a `Sign` cannot be put in one.
- **The first unit** builds all of this and converts no site.

**Changes to the approved text** (`crates/geom-core/README.md`, the consumed-extent bullet).
1. Replace "an All claim its cover, `SomeNonzero` its point and that point's stand-off" with "an All claim its cover, `SomeNonzero` its point and a bound from below on that point's stand-off". Without it the conversion in the next sentence cannot be written: an All claim knows a floor, not the point's value.
2. Replace "A reach holds its region as a cover and no carrier." with "A reach holds its region as a cover, the points known on it, and no carrier. A known point is read off the record where the reach is built (a vertex, a point of an edge's carrier inside its span, a point of a bounded carrier that is the whole face), never one a reader computes."
3. Add to the page's Open list: "What a section's class, built on a pose's definite arm and served over a reach (a tilted ellipse, a crossing-axes stance, two generators through an apex), holds of that reach."
4. No change to the half-width sentence. "By any bound that holds there" already admits the cover's own range.
5. No sentence on a tilt times a lever decided alone. The first half would restate the text; the second would bind every general-lane construction.

**Worked example (the row's hinged slab).** A face 100 long and 1 deep is hinged on its long side; the other plane is turned 0.5ε per unit of depth.
- Today the tilt is levered at about 50 and reads Apart.
- Here the face's cover against the plane reads [0, 0.5ε]. The far row is Zero, so the answer is `AllZero`.
- Turned ten times harder, the far vertices stand 5ε off, giving `SomeNonzero` at one of them.
- Between the two, it is refused in band.

**Left possible that should not be.**
- A caller can state a wrong datum or tilt in the second bound. It cannot state a length, a cover or a point.
- A claim does not name the carrier its stand-off is against; the verdict that wraps it does.
- Section classes built on a pose's definite arm (item 3) are not yet covered. Their function is not a point's distance from a carrier, and neither design says how their claim is read.
- A new verdict type holding a bare `Sign` about an extent is held only by review and a gate.

**Confidence.**
- Recommendation: likely.
- The cover's range is exact for a plane face: sure, by reading `face_cover_in`.
- It is tight on curved faces: unsure. A loose cover refuses; it does not answer falsely.
- Item 3 is a real gap and not a misreading: likely. I read `ruled_parallel` and two disposition rows only.

## For the orchestrator

- **Converged with the other reply** on everything except: text item 3 (an Open item in place of their reworded sentence), and the wording of item 1, where we have each taken the other's first wording. I give the reason for mine in P4.
- **The unit's row must name the cover's-range bound as the primary one.** The text licenses it but does not prompt it, and the row's pinned probes answer only under it.
- **File a row** for `ConsumedExtent`, `PairExtent` and `FaceReach` as extent shapes the "one type" clause does not yet govern; the two existing rows cover only `Measured` and `Face`. The `boxes` row's "one production caller" of `Reach::of_frame` is stale.
- **Section classifiers.** The disposition's "needs" entry for `ruled_parallel` is a consumed point at a known axial distance from the hinge. That is the levered point form both designers dropped from code, applied to an axis rather than to the point's own distance. If those sites are in this row's scope, the claim doors need a function other than point-to-carrier distance, and a caller-supplied function reopens the hole. I would settle item 3 before any unit touches them.
- **`ZeroAs`:** two sites read at their call lines on the branch; I did not read `decide_past_a_zero`'s other callers.
- **Not checked:** the disposition beyond ranks 1 to 5 and the (f) summary; `origin/oneround/verdict-use` (not in the clone).