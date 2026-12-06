## For Ev

**a. Final state. The design has not moved; what this fork asks to be built has narrowed.**
- At a straight-angle corner of one face, the certificate reads the next edge's piece at the vertex one order up: the sign of its bend, and the dip decided within ε.
- Bend toward the face: the corner is read from its shared edge, as a convex corner is.
- Bend away, or undecided: the two edges are read as one curve through the vertex (the "run"), where that reading exists. Where it does not, the pair refuses as uncertified.
- Tier 3 keeps nothing new. The sibling row is a different question.
- What narrowed: "the run on every chart, the table gone" is no longer something this fork builds (b).
- The readings of the measurement that settle it:
  - the pair certifies under the order-up switch, read from the shared edge, at depth 0 m;
  - the run does not present this corner even with the table off.
  This is the third outcome I named in round two, and it confirms the state.

**b. The fallback is another unit's question, with a pin question attached.**
- The run stays in the state as what a bend-away corner gets. Wiring it on a cylinder, cone or sphere is EMBEDCHART's open row, not this fork's: the witness bends toward the face and no measured body here needs it.
- Result 1 adds a limit for that row. The run admits no far end of the shared edge in its rectangle, so a corner on a very short shared edge is not presented by it at any depth.
- I read both pins and worked each fixture by hand (nothing run). In each the run's region is the face's:
  - *Tangent, standing on the rim's other side*: the curve arrives level with the rim and above it. The face lies under the curve, then under the rim. That is one graph over u, and the reported rectangle tops out at 0.50025, the curve's own height over those columns.
  - *Rises back across the rim*: the curve dips below the rim's line, then crosses back above it at u ≈ 1.9. The rim and then the curve are again one graph over u, with the face below.
- So I see a pin problem and not a soundness problem: both pins guard the line reading ("Red if `leaves_line` admits…") by asserting that nothing reads the corner. Once the run exists they must assert which reading took it, or a wrong admission by the line would pass unseen.
- Not checked: the run's handling of copies a whole turn on, on a cylinder's periodic axis. That belongs to that unit's review.

**c. The order: order-up first is the intended state.** The consideration that decides it is which separators can read the result. The reading from the shared edge leaves the zero on that edge, so a plane, a face's own surface and a graph can each sign the pair. The run's zero follows the next edge, and `sign_on` reads it under one separator only, a graph built along that edge. The three pins that moved are pins of which reading, and no verdict of theirs moved.

**d. The words.** In `[topology.tiers]`, after "Where tier 3 holds no fact, these readings are the only ones." and before "A cell holds none of a face only where it lies off the face.":

> "A face's corner is a straight angle where its two edges leave the vertex along opposite rays. There the first edge's curve, continued past the vertex, is tangent to the second edge. Which side of that curve the second edge stands on is read one order up, over its piece at the vertex. The bend is the second derivative of the edge's distance off that curve; its sign is read off its enclosure. The dip is how far the edge can stand on the wrong side beside the vertex, for the rate the first order leaves. It is a distance, decided within ε. An edge that bends to the face's side is read as a convex corner's edge is. One that bends away, or whose bend no piece decides, is read with the first edge as one curve through the vertex. That reading asks no angle. Where neither holds, the pair refuses as uncertified, not as a tangent contact. Tier 3 keeps no fact of a straight angle: the body is valid whichever way the edge bends."

**e. The unit.** Build the order-up reading first in the one walk `leaves_line` and `leaves_curve` share (`walk_from_vertex`), on the piece at the vertex only, tried when the first order does not sign that piece. `leaving` (a straight edge off a curve) has the same hole and follows in the same unit if a body reaches it. The chart-curve rows `Harmonic`, `IsoLine` and `IsoArc` get an enclosure of the rate's rate; `Harmonic` covers the witness's ellipse and a plane's conics. A kind with none (`Fitted`, `General`, `Spiric`, `FocalSection`, `Projected`) reads the whole line, so its bend is undecided and it behaves as today. The dip is the rate enclosed at the vertex's parameter, squared, over twice the least bend, through the chart's speed, held within ε on its own. Must-refuse neighbours:
- the tangent curve on the rim's other side, which stayed unread under the fixed switch;
- the curve that rises back across the rim;
- the vertex slid off the ellipse's lowest point until the dip passes ε, with the partner under it;
- the horn (a tied vertex).

Left to other units: the run on curved charts and its two pins (EMBEDCHART), the 52 ε gap between `6v1` and `9v1`, and the sibling's typing.

**Confidence.** The state: likely, now measured on the witness pair. The two pins being a wording matter: likely, by hand. The body certifying whole: no, until the separate `6v1` against `9v1` defect is answered.

## For the orchestrator

- **Checked in the tree.**
  - Both pins and their fixture `rim_corner` (`presentation_rows`): the rim `v = ½` runs from `(1, ½)` toward `u = ½` with the face below. Pin 1's curve is `u = 2 − t`, `v = ½ + a − a·cos(t − 1)`. Pin 2's is `u = 1 + t`, `v = 1.4 − sin(t + asin 0.9)`.
  - `present_corner`'s run argument (steps 1 to 3) and `sign_on`'s `Zero::Curve` arm, as in round two.
  - `reading_in`'s plane arm admits a curve only where its row is harmonic or enclosed-only, so `Harmonic` reaches the three plane pins.
- **Not checked.** Any build; the probe's code on `origin/embed/corner-run-probe`; whether `harmonic_rate` is isotone.
- **The lane's correction is a mutant.** The bend is signed by the face's side alone and not by the end's direction (the height is ½h″(t − t_v)², even in t). Ask for "bend signed with `away`", red on a corner at an edge's finish end. The other mutants stand from round one: the dip bound dropped, the bend read at the point only, the face's side flipped.
- **Re-pinning under the unit.**
  - The three run-identity pins become line pins: `a_line_tangent_to_the_arc_at_the_corner_is_read_with_it_as_one_run`, `a_planes_line_edge_is_read_through_its_corner_with_an_arc`, `the_graph_runs_on_along_an_arc_the_cell_reaches_at_the_vertex_alone`.
  - Each needs a bend-away twin that stays the run. Otherwise the run path and PR 8036's graph separator lose their rows on planes.
- **The probe's switch is not the reading.** It lets a piece through on an `f64` estimate with no dip bound. The 18 walks and the one moved verdict size the unit, not prove it; the unit re-measures with the enclosure.
- **The body needs decision 1 as well.** Under S0 it still refuses at `2v1` against `9v1`. The witness row should therefore be pinned on the pair asked alone until the widths are signs and the `6v1` against `9v1` defect is answered.
- **For EMBEDCHART's row.** Add:
  - result 1's limit (no far end is admitted on a run's rectangle);
  - the two pins to re-word as reading-identity pins, each kept red under its line-admission mutant;
  - the review claim on whole-turn copies.
- **The 52 ε pair.** It is the same sliver arc `20v1` seen from two faces that share nothing. The lane's note that the part asks run only where something is shared is the lead for that row.
- **On agreement.** If the other two hold "order-up first, the run where it exists, the table left to EMBEDCHART", the three states are one. If either still makes the table's deletion part of this unit, that is the one remaining difference, and it is sequencing, not design.
