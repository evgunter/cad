## For Ev

**My recommendation, round 3 (likely).** The core has not moved since round 2. The fallback has: it now belongs to another unit.
- At a corner of one face, the certificate first reads the next edge's rate where it leaves the vertex, as a sign at that one point.
- If that sign is decided, the corner is read at first order, as today.
- If it is not, the certificate reads the edge's piece at the vertex one order up. It reads the sign of the edge's bend off the shared edge's curve continued past the vertex, held against no band. It also reads the dip, at most rate² ÷ (2 × least bend), in metres, decided within ε.
- Bend toward the face: the corner is read from its shared edge, the "line reading".
- Bend away, or no piece decides it: the corner is read as any reflex line corner is, by the one-run reading wherever that is wired.
- Tier 3 keeps nothing new.
- On the witness: the pair `2v1 × 12v1` is Embedded in both fillet orders, presented by the line reading. The least bend is 0.1 and the dip is 0 m. The run never presented this corner. That is measurement result 2b and FINAL point 2.

**b. The fallback: "the run on every chart" leaves this fork.** It becomes EMBEDCHART's open row (`a-cylinder-or-cone-reflex-line-corner-is-read-by-no-run`), with its safety question answered.
- Need: no measured body needs it. The witness certifies without it, and the run did not present the witness's corner even with the table switched off.
- Safety, from reading the two pins in the tree:
  - `a_curve_tangent_to_a_rim_at_the_corner_is_not_read_by_the_line`: the curve stands above the rim, the face is below. Rim and curve form one graph over u, with the face below it.
  - `a_curve_that_rises_back_across_the_rim_is_not_read_by_the_line`: u = 1 + t advances, so again one graph over u, with the face below.
  - In both, the run's region is exactly the face. The pins' names and docs ("Red if `leaves_line` admits …") are about the line reading; only their asserted value fixed "nothing reads it" on a cylinder.
  - So the run presenting them is the run's argument working, not unsoundness (likely). That unit should re-pin them as "not by the line; by the run".
- Until it lands, a straight corner that bends away from the face on a cylinder, cone or sphere chart refuses, as a reflex corner there does today.

**c. The order: the second-order line reading comes first, before the run.**
- The deciding consideration is which fact the pair's separator can use.
- The line reading proves the face lies on the shared edge's side of its continuation, so the partner's own surface signs the pair.
- The run's zero runs on past the vertex. `sign_on` signs it only under a graph separator built along that edge, never under a plane or a carrier.
- The witness shows the cost: the line reading's region admits the arc's far end 13v1, where the run's region refuses it.
- The three pins that move to the line reading are pins of which reading presents a corner, not of a verdict; no verdict moved. They get re-pinned.
- Trying the second-order reading only where the run fails would make the reading depend on another reading's failure in a cell, and would prove the weaker fact where the stronger one holds.

**d. The words.** In `[topology.tiers]`, directly after "Where tier 3 holds no fact, these readings are the only ones.", add:

> A face's own corner can need the same second look. Two edges of one face meet at a straight angle when they leave the vertex along opposite rays. There the second edge is tangent to the first edge's curve continued past the vertex. Its bend is how fast it turns off that continued curve, toward the face or away. Its dip is how far it can stand on the wrong side of that curve beside the vertex. The certificate reads the bend's sign over the piece at the vertex and decides the dip within ε. A bend toward the face reads the corner as a convex one. A bend away, or one no piece decides, reads the two edges as one curve through the vertex. The body is valid either way, so tier 3 keeps no fact of it.

No recourse is named: a flat joint is a valid shape with nothing to move. I withdraw my round-1 clause, which named the sibling and gave a recourse. The words are new ratified text, so they wait for your sign-off.

**Confidence.**
- The final state: likely.
- The run's region is sound on the two pins: likely (read from the tree, not run).
- The words are complete: likely.

## For the orchestrator

**e. The unit.**
- *Readers.* Build the reading in `walk_from_vertex`'s rise, on the piece at the vertex only, for `leaves_line` first (the witness). Then `leaves_curve`, and `leaving` (a straight edge off a curve), which has the same hole.
- *Trigger.* The rate's enclosure at the vertex's own parameter.
- *The new enclosure.* A rate-of-rate enclosure on `geom_brep::Pcurve` for `Harmonic`, `IsoLine` and `IsoArc`. I checked: these three have closed-form rate boxes in `pcurve_cache/rate.rs`. That also covers a plane's computed images, if those are harmonic; check. Every other kind (`General`, `Spiric`, `FocalSection`, `Projected`, `Fitted`) answers the whole line, so its bend is undecided and the corner reads exactly as today.
- *The probe's estimate is not the enclosure.* The probe's `f64` central-difference estimate is not what ships.
- *Re-pins.* The three reading-identity pins listed in FINAL step 3, to "by the line".
- *Mutants.*
  - Drop the dip.
  - Read the bend at the vertex point, not over the piece.
  - Sign the bend by `away` (the probe's own first bug).
  - Flip the face's side.
- *Must-refuse and must-not-read neighbours.*
  - The tangent-on-the-other-side pin must stay unread by the line.
  - The vertex slid along the ellipse so the dip exceeds ε, with the partner face under it.
  - The horn: two edges along one ray, which is a tie and decision 2's case.

**Left to other units.**
- The run on every chart and the re-pin of the two pins: EMBEDCHART's row.
- The 52 ε near-miss between `6v1` and `9v1` that the cell walk cannot part: the lane's new row. The witness body still refuses on it, so this unit claims the pair, not the body.
- The sibling's stuck typing, which can share the point-sign helper.
- Decision 1's widths read as signs.

**What I checked and what I could not.**
- Checked: the two pins and the fixture `rim_corner` in `injective.rs`; the row kinds in `rate.rs`; the measurement file against your summary, which matches it.
- Not checked: `sign_on`'s handling of the run's zero (I took it from both other reports and the closed PR 7320 row); `run_from_line`'s soundness beyond its argument's doc; whether plane chart curves are harmonic rows.
