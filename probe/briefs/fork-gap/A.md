## For Ev

**Recommendation (likely):** add no new mechanism and change no site. Change the read door's exact method instead. Today, when the door's first-order read leaves a margin unsettled, it reads the margin's *plain* normal form. It should read the normal form with every piecewise operation (`select`, `min`, `max`, `abs`) replaced by its arm wherever the box decides that arm. That form already exists: it is the "early" form that the identity test's ladder builds, using the certified decision read at each arm. The decision read must also be allowed to go as deep as the expression nests (today it gives up after 8 nested atoms). Measured: the wall's gap then reads `[0.189642559296957, 0.189642559296958]` (the constant itself) at ±0.25, ±0.45 and ±0.6, on both the extrude door's slab and `lined_brick`.

**This alone does not close the row (sure).** The walls are stopped first by the top cap's turn about the crossing (`turned_inside`), not by the gap. Under this change they still read only to ±0.1: the turn reads `[−4.71, 1.90]` at ±0.12, and from ±0.15 up it reads *invalid* (its value's interval is undefined somewhere over the box). The gap stopped the walls only at widths the turn already refuses.

Terms used below:
- **Member**: one model of the box.
- **Margin**: the number whose sign a decision reads.
- **The door**: `sym/read.rs`.
- **First-order form**: the margin as `c + Σkᵢεᵢ + r·δ`, read operation by operation, where `r` is the remainder.
- **Normal form**: the exact symbolic rewrite, a quotient of polynomials in the parameters and atoms. An atom is a `sqrt`, `abs`, `min`, `max` or `select` of a form.

### Premise check
1. **The door already encloses all five operations named in the question (sure, traced node by node).** None of them is opaque, and none is where the width comes from. The width starts upstream, at the aim point:
   - `loop_aim` steps the aim by half its smallest clearance to the face's other edges. The clearance comes from `edge_clearance` and then `Line::chord`.
   - For an upright edge, that path writes a constant direction as chord over length, `−h/√(h²)`.
   - It also clamps a foot's parameter at a tie that holds at every member: `h²/√(h²)` against the length `√(h²)`.
   - At every member each of these equals a constant. Their first-order forms carry second-order remainders: 0.47 for the direction and up to 21 after the clamp's quotient.
   - By the gap's dot product `e·n` the remainder is 1.5–2, about ten times the margin of 0.19. The `abs`, root and four-way `max` only pass it on. The rounding charge is about 1e-15.
2. **A first-order form cannot see that a value is constant unless the path to it is affine (sure).** E12 rejected affine forms as the lane's scalar for this reason: they are O(w²) on nonlinear expressions. The normal form is the method that can see constancy. It failed here for two reasons, both measured:
   - **(a) The door reads the plain form.** In the plain form `select` stays an atom, and a `select` atom has no enclosure, so the method returns nothing.
   - **(b) The early form also fails until the depth limit is lifted.** The decision read that settles its arms (`signed::ENCLOSE_DEPTH = 8`) gives up at 8 nested atoms, and these arm differences nest 11 to 16 deep.
   - The term and degree budget plays no part: 64/8 and 4096/128 give the same result.
   - With both fixed, the gap's form encloses at depth 0, which means it has collapsed to the constant.
3. **The question as posed has no answer that helps here (sure).** It asks whether to enclose those operations or treat them as opaque. They are already enclosed, and treating them as opaque would lose everything. The actual question is which method the door uses, and that is what this answer changes.

### Ratified text
None needs to change (likely):
- E12's door sentence, ratified by Ev on PR 7852, names no method: "any certified enclosure of the value's expression over the box's brackets".
- Choosing the plain form and the depth of 8 were the implementer's calls in PR 8459, made for cost.
- The decision reads are certified over the box. So the resolved form equals the expression at every member of *this* box, not everywhere. That is enough for a read, and the door's zero is already "measured, not proven".
- The structural question stays value-free, as E12 requires.
- E12's "touches no site" holds.

### The answers as final states
- **A. The door reads the box-resolved normal form (recommended, likely).**
  - *What becomes true:* any margin built from piecewise and radical operations whose arms the box fixes (or ties) reads as its constant, at any width and at every site, with no site re-spelled.
  - *What stays possible, correctly:* a branch that really changes inside the leaf stays an atom, reads loosely, and the driver splits the leaf.
  - *Cost (unmeasured):* forms took 3 to 41 ms an ask, against 0.5 ms for the first-order read (PR 7852), and deeper decision reads cost more. They run only where the first-order read is unsettled.
  - *Reversible:* yes, the change is internal to the door.
  - *The depth limit:* it should become a work budget rather than a count of levels.
- **B. Re-pose the site.** Step a wall's aim from an edge that does not move, or state the clearance chord's direction exactly. This fixes one instance. The same pattern (a constant computed through a nonlinear spelling) recurs at every reader. It changes where aims land at `f64`, and it breaks "touches no site". Rejected.
- **C. Subdivide inside the door,** bisecting the box until the first-order read settles. This is sound and general, and it also decides margins that are not constant. But it never reads a constant *as* a constant: the cost grows with width (about 2 cuts at ±0.25, 4 at ±0.5 here), and it repeats the driver's own split. It could later be a third method for margins that really vary. Not this answer.
- **D. Taylor forms of higher order:** O(w^{k+1}) and heavier. They have C's objection for constants and E12's objection for identities.
- **E. Change what the ray asks:** not needed. The gap test is a correct question, and its expression is what it should be.

**Decisive measurement still to take (for a probe):** the door's corpus instruments with A switched on, namely the tour's 4 drives, the editor's 312 test drives and the tilted cut. Read leaf time, asks decided by the form, and certified mass.
- If the cost holds near PR 7852's ≤1.1×, take A as stated.
- If it is too high, keep A but put the deeper decision read behind a per-leaf work budget.

## For the orchestrator
- **Error in the brief:** it calls the gap the stop and the turn the next one. The turn binds first, at ±0.12, and the gap only from ±0.15. The row's 12-20 table has this right. With A, `remeasure_door_slab_each_aim_per_face` reads the walls to ±0.1 as before, and at ±0.15–0.45 they stop at `side_at_infinity_winding` (Invalid). Closing the row needs the turn traced the same way. The door skips its form method for an invalid value (`held &&` in `read_in`), and the first-order read under `Domain::Checked` declines, so the turn's next question is about invalid values. Untraced: whether its width also comes from the aim.
- **Measured, with what was run:**
  - Scratch worktree `/home/user/designer-scratch/wt`, based on main `69edb32daf`. Nothing is pushed.
  - The door is read on the early form under the env var `READ_EARLY`; `ENCLOSE_DEPTH` is raised to 64; an env-gated trace `READ_TRACE` is added.
  - The test is `designer_trace_lined_budget`, in `side_reader_remeasure_rows.rs`.
  - Plain form with depth 64: no change (`select` atoms). Early form with depth 8: no change (depth exhausted). Early form with depth 64: the gap reads the constant.
  - `geom-core` `sym::read` and `sym::signed` pass with the early form on (36/36). Nothing broader was run.
- **Soundness point for the unit:** `forms_early` is cached for the whole leaf, and `Sym::param_over` clears only `points` and the door's memos when a bracket moves. A form resolved by decision reads under the old bracket would be stale. The unit must forget it, or answer `Zero` only on the new enclosure, as `read::settled` does. This may already be latent in the identity ladder's early walk; not checked.
- **Provenance:**
  - E12 "no funnel site is edited" / "touches no site": agent text, ratified on #1712 with "lgtm". Ev's own words there: "make this parameter-aware … that's the whole point".
  - PR 7852, in Ev's words: "standardizing on this sounds good", "can work in a unified, comprehensive way", and the worry "compute time might be prohibitive", which is the cost measurement above.
  - Plain form and depth 8: PR 8459's body.
- **Off-question:** E12 limits the structural question (choosing an exact axis over a chord divided by its length) to the profile hop "and for nothing else". `edge_clearance`'s chord is that same shape. A makes that irrelevant here; I am not recommending that it be widened.
- The doc on `ENCLOSE_DEPTH` calls declining "the conservative direction". It is conservative for soundness but not for reach; that doc should say it is a cost wall.
