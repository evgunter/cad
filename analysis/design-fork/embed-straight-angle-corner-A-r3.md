## For Ev

**a. The final state (likely), and what moved since round two.**
- *Definitions.*
  - A **straight angle** is where one face's two edges leave a vertex along opposite rays.
  - The **rate** is how fast the next edge moves off the first edge's curve continued past the vertex.
  - The **bend** is how fast that rate grows.
  - The **dip** is how far the next edge could stand on the wrong side of the continued curve: at most (rate at the vertex)² ÷ (2 × the least bend), in metres.
- *When the order-up reading runs.* The certificate first reads the rate at the vertex's own point, as a sign. Where that point reading contains zero, it reads the bend's sign over the next edge's piece at the vertex, and decides the dip within ε.
- *Bend toward the face.* The corner is read from its shared edge, as any convex corner is.
- *Bend away, or no piece decides the bend.* The corner goes to the one-run reading (the two edges read as one curve through the vertex) wherever that reading is wired. Elsewhere it stays unread, as today.
- *Tier 3* keeps nothing new.
- *What moved.* Round two also put "the run on every chart, the surface-kind table gone" into this fork's state. It is now another unit's work. The measurement moved it:
  - Result 1: even with the table off, the run does not present the witness. Its own clearing step refuses the short arc's far end 13v1 and the ruling 25v1.
  - Result 2b: the order-up reading alone certifies pair 2v1×12v1 in both fillet orders, by the line reading. The rate at the vertex reads zero to the last bit, the bend is 0.1, and the dip is 0 m.
  - So the run is not needed for this body, and my round-one "run only" answer is dead for it.

**b. The fallback is EMBEDCHART's row, with one safety finding attached.** That row is `a-cylinder-or-cone-reflex-line-corner-is-read-by-no-run`. I read the two pins the run switch moved:
- *The curve tangent to the rim and standing on its other side.* The rim continues into the curve as one graph over `u`, with the face below it.
- *The curve that dips below the rim and rises back across it.* `u = 1 + t` is monotone, so the rim and curve are again one graph over `u`, with the face below.

In both, the run's own argument holds: every column of the cell holds one point of the run, and the face lies on one side. So by its argument the run's region is sound there. Each pin's comment says it is red if `leaves_line` admits the corner, so the pin is about the line reading, while its assertion is "no reading at all". The fix is to re-pin each to assert that the line refuses and the run presents.
- This is likely, not measured: I checked the geometry against the argument, not the run's checks cell by cell. That unit should add a row checking the run's region there.
- No body pinned must-refuse moved under the run switch.

**c. The order: the order-up reading first is the intended state (likely).** It moves three plane corners from the run to the line reading. The deciding consideration is that the line reading proves the stronger fact: the face stands on its shared edge's side of the continued curve. Then the partner's own surface, or a plane through the edge, can separate the pair. The run's zero continues past the vertex along the next edge, so only a separator built as a graph along that next edge can sign it (`sign_on`, `past_read`). The measurement adds a second reason: the line reading's rectangle admits the far end of a short edge where the run's does not. No verdict but the witness's moved. The three pins name a reading, so they are re-pinned and no body changes.

**d. The words.** In `[topology.tiers]`, directly after "Where tier 3 holds no fact, these readings are the only ones.":

> One face's own corner can also need the next order. A straight angle is where its two edges leave the vertex along opposite rays. There the next edge leaves the first edge's curve, continued past the vertex, at a rate of zero. The certificate then reads the bend: the sign of that rate's change over the next edge's piece at the vertex. It also reads the dip: how far the next edge could stand on the curve's wrong side. The dip is at most the vertex's rate squared over twice the least bend, and is decided within ε. Where the bend is toward the face, the corner is read from its first edge. Where it is away, or no piece decides it, the two edges are read as one curve through the vertex. Where neither reading holds, the cell is split, as at any unread corner. The body is valid whichever way the edge bends, so tier 3 keeps no fact of it.

The words are needed because the dip is a distance conceded at a new kind of site, one face's own corner. The merged sentence lists only contacts along one ray, and its refusal recourse ("the relative curvature's reciprocal") would tell a user to change a valid shape.

**Confidence.**
- The final state: likely.
- That the run is sound at the two pins: likely, from its argument; not run.
- That the witness body certifies: no. It now refuses at faces 6v1 and 9v1, which share nothing and are 52 ε apart. That is filed separately and is not this question.

## For the orchestrator

**e. The unit.**
- *Where it goes.* Put the piece-at-the-vertex arm in `walk_from_vertex`, so `leaves_line`, `leaves_curve` and `leaving` all get it.
  - Point test: the rate's enclosure at `t_v`.
  - Where that contains zero: a mean-value enclosure of the second derivative over the piece, signed by the face's side (`sigma`) alone. The probe's first build had a `sigma*away` sign bug; make that a mutant.
  - The dip: the rate's high end at `t_v`, squared, over 2 × the least bend, through the chart speed, decided within ε. It is held beside `on_vertex`'s gap, each within ε, as decision 4 holds the depth beside the edge's own ε.
- *Chart-curve kinds.* Give a second-derivative enclosure only to `Harmonic`, `IsoLine` and `IsoArc`, which have closed forms (I did not reread `rate.rs`; this is from the round-two check). `General`, `Spiric`, `FocalSection`, `Projected` and `Fitted` read as today: undecided, then the run where it is wired, else unread.
- *Must-refuse neighbours.*
  - An `Interval` body whose bracket family holds a joint off tangent by more than √(2εκ), κ the bend, so the dip passes ε, with the partner face under it.
  - The bend-away pin, which must stay unread by the line.
  - The horn: two edges leaving along one ray, which is tier 3's tie.
- *Mutants.* Drop the dip bound; read the bend at the vertex's point only; flip the side.
- *Re-pins.* The three plane rows named in the measurement, each to "read by the line".
- *Left to other units.*
  - The run on every chart, and the two pins with a soundness row: EMBEDCHART's row.
  - The 6v1×9v1 near miss, a non-sharing pair the cell walk cannot part (the lane is filing it).
  - The sibling row's stuck typing, using the same point test.
  - Second-derivative enclosures for the other chart-curve kinds.
  - The cone's focal image.

**Checked in the tree.** The two pins and their doc comments at `crates/topo/src/injective.rs` around lines 32174 and 32573, and the "one run through the vertex" argument in `present_corner`'s doc.

**Not checked.** Whether the run's step-2 conditions actually held in the two pinned cells. I took the run's presentation from the lane.

**Ev's PR.** The sentences are new text that binds future work, so they go to Ev as an `[ev]` PR. The unit can be built under PR 8533's principle sentence meanwhile.
