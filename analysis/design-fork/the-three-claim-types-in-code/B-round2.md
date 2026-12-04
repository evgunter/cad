**P1. Whether the half-width sentence needs changing.**
- **Read.** The bullet has two sentences:
  - "A claim about every point is proved on a set that holds the extent, its cover, by any bound that holds there, and stands over any part of the extent."
  - "So the tilt times the cover's far distance from that site, whichever it is, is the half-width of an interval about what the datum reads there, and every point's stand-off lies in it: a claim about every point."
- **What that means.** The first sentence *licenses* the cover's range, since it is a bound that holds on the cover. Nothing in the text *names* it; the only bound spelled out is the tilt one, introduced with "So", as the consequence. An implementer reading only this text would build the tilt form. That form is what every site builds today (`coincident_over_extent`, the levered sites), and it is why the row's probes refuse.
- **Where I stand: I move back to amending**, as a clarification rather than a correction. It names the general bound and keeps the tilt bound as the coarser one. My line-lever version stays withdrawn: the other reply is right that the line's direction `n_A × n_B` is undefined for coplanar faces.

**P2. Whether the other extent shapes are this recommendation's.**
- **(i) The filed issues cover only the two variants.** I read both. `reach-readme-says-no-vouched-length…` names `Reach::Measured` and `Reach::Face` only. `reach-lever-from-reads-no-pivot…` is about those two as well. Neither names `ConsumedExtent`, `PairExtent` or `FaceReach`.
- **(ii) `Reach::of_frame` has no production caller.** Grepping `topo` and `geom-brep` finds no non-test call. The first issue's 2026-11-19 addendum ("the one production caller (`boolean::join`…)") is stale.
- **(iii) No false claim and no stranded site.**
  - `PairExtent` and `ConsumedExtent` hold an `ExtentBall`, which maps onto a cover-holding reach.
  - `FaceReach` holds two levers and no cover, so the split cannot mint from it. But the split holds the face, so it builds a cover reach from the face directly.
  - The three production `Reach::of_face` sites (`cover::cone_face_reach`, `join::surface_pair_reach`, `chord_join::wall_face_section`) are refused at the mint by type. Each holds its face.
  - The worst case left is a duplicate shape, not a false claim.
- **Where I stand: I hold.** The folding is right but separate work. Widen the filed issue to name the other three shapes, and correct its stale `of_frame` line.

**P3. The sentence on a tilt times a lever decided alone.**
- **Ranked sites 1 to 5** of the disposition (the split's `line_pairs`, `ruled_parallel`, `pn_apex_section`, `cylinder_axes_parallel_reported` → `decide_stance`, `section_cert`) each act over the reach: they pair crossings or build a section used over it. The approved last sentence settles them: "Where none of the claims a verdict acts on is proved, the reading is in band and is refused as one." So each needs a claim or an in-band refusal.
- **The class-(f) list** is orientations, parameter orderings, windings, half-angle guards and solver rank tests. None is a verdict over an extent. The bullet governs only "a verdict over the extent", and the lever bullet levers a reading "only where that displacement is what is held against the tolerance". So they stay a `Sign`.
- **Where I stand: I withdraw the sentence.** Every site's treatment is already settled without it; my reworded sentence only restated the last sentence.

**P4. Text change 1's wording.** "Its point and a bound from below on that point's stand-off." Under it, a point of a spline carrier holds its distance from the other carrier's cover, which is a bound from below because the cover holds the carrier. Its side is defined only where the cover lies wholly on one side of the point.

**P5. Who decides the four open items.**
- **`Arc` or borrow:** the first unit's implementer. It has no design consequence beyond `PairVerdict` ceasing to be `Copy`.
- **The signed line form for corners:** the first unit's implementer. The text already names it ("against another direction out of it").
- **Whether a claim names its carrier:** Ev sees it, under "left possible" below. Both of us lean no.
- **`Acts::ZeroAs`:** the dihedral unit decides it when turn-lever's sites convert. Not Ev now.

**On the other reply's points about my earlier reports:**
- I accept all three:
  - the floor-is-a-bound claim fails where the datum is itself a tilt times a lever (`pn_apex_section`);
  - the gate should pin callers by file, as `lever-doors.sh` does, not count escape hatches;
  - the turn-lever `extent.rs` stat I quoted was two-dot.
- No cover has a containment test, so a conversion that takes only the claim's own extent's points is right. `over(part)` still needs a ball-in-ball test.

## For Ev

**Recommendation (likely).** Put the three claims (`AllZero`, `AllNonzero`, `SomeNonzero`) in `geom_brep`, as concrete types with private fields, beside the consumed extent. Two doors make them; every other deciding door keeps returning a plain `Sign`.

**Terms.**
- *Stand-off*: a point's distance from the other carrier.
- *Cover*: the set the extent is read as.
- *Known point*: a point the extent's own construction placed on it.

**The design.**
- **The extent holds its known points.** They are placed only by its constructors:
  - a stored vertex;
  - an edge's carrier read inside its span (ends, middle, samples);
  - for a face with no boundary, a point of its whole carrier.

  A gate pins the constructors' callers by file.
- **The All door.** It mints `AllZero`, `AllNonzero`, or refuses in band. The caller supplies only how the datum is read at a site the extent picks. The door works out the bound itself from the extent: the cover's own range across the other carrier, or, more coarsely, a datum plus a first-order tilt times the cover's far distance from that site.
- **What an All claim holds.** Its extent and its margin. It stands over a part only by a check that the extent holds the part.
- **`SomeNonzero`.** It is minted by reading one known point's stand-off directly, with a "farthest on each side" read built over that. `AllNonzero::at(p)` accepts only the claim's own extent's points. No levered value mints `SomeNonzero`.
- **Every other door mints nothing.** `decide_across`, `Margin::levered`/`sagitta`, and the both-bounds doors (`LeverBounds`, `ReachBounds`) return a `Sign`. Extent verdicts hold claims, so a `Sign` cannot stand in for one. The both-bounds doors retire as their sites convert.
- **First unit.** It builds all of this and converts no site, so no decision moves.

**Text changes** (geom-core README, "Float rounding", the consumed-extent bullet).
1. **The `SomeNonzero` payload.** The present wording makes "`AllNonzero` proves `SomeNonzero` at any known point" impossible to write, because an All claim knows a floor, not a value.
   - Replace: "Each is a type that holds what proves it: an All claim its cover, `SomeNonzero` its point and that point's stand-off."
   - With: "Each is a type that holds what proves it: an All claim its cover, `SomeNonzero` its point and a bound from below on that point's stand-off."
2. **Who places known points.**
   - Replace: "A reach holds its region as a cover and no carrier."
   - With: "A reach holds its region as a cover, and the points known on it, and no carrier. A point is known on it only where its construction places it (a vertex, a point of an edge's carrier inside its span, or a point of the whole carrier of a face with no boundary), never where a caller computes it."
3. **The bound over the cover.** As written, the tilt bound reads as the rule, and under it the row's probes refuse where they should answer.
   - Replace: "So the tilt times the cover's far distance from that site, whichever it is, is the half-width of an interval about what the datum reads there, and every point's stand-off lies in it: a claim about every point."
   - With: "The cover's own range across the other carrier is such a bound. A coarser one is the tilt times the cover's far distance from that site, whichever it is: the half-width of an interval about what the datum reads there, which every point's stand-off lies in."

**Worked example (the row's hinged slab).** A face 100 long and 1 deep, hinged on its long side; the other plane is turned 0.5ε per unit of depth.
- Today the tilt is levered at about 50 and reads Apart, so the split refuses.
- Under this design the face's cover read across the other plane is [0, 0.5ε], so the door mints `AllZero` and the split answers.
- Turned twenty times harder, the far vertices stand 10ε off. The door mints `SomeNonzero` at the far vertex, with its side.
- With the planes exactly coplanar, the range is [0, 0].

**What is left possible that should not be.**
- A caller can state a wrong datum or tilt formula.
- A claim does not name the carrier its stand-off is against, so a claim about one pair could be handed to a consumer of another. We both lean against adding the tag.
- A new verdict type that holds a bare `Sign` about an extent is caught only by review.

**Confidence.**
- Recommendation: likely.
- The cover's range is exact for a plane face (it is the convex hull of the boundary): sure, by reading `face_cover_in`.
- Tight enough on curved faces: unsure. A loose bound refuses; it never claims falsely.
- No site needs a levered mint of `SomeNonzero`: likely.

## For the orchestrator

- **Remaining difference with the other designer:** P2 only, in or out of scope. Neither choice admits a false claim.
- **Stale or narrow tracker text:**
  - The `reach-readme-says-no-vouched-length…` addendum names a production caller of `of_frame` that no longer exists.
  - It does not name `ConsumedExtent`, `PairExtent` or `FaceReach`.

  A writing lane should update it.
- **For the first unit:**
  - A true distance replaces the linearized `implicit_residual` for point reads.
  - `torus_distance` moves into `geom_brep`.
  - A spline point's bound comes from its distance to the cover.
- **Not checked:**
  - how tight curved-face covers are;
  - the disposition's reads beyond ranks 1 to 5 and the (f) list's character.
- **Sagitta issue:** still to file, if a reviewer confirms that a Zero arm at `splitting::rules`' `Margin::sagitta` is acted on.