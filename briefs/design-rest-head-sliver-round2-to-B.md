# Round 2 to designer B: a rest's head that stops short beside a thin sliver

You are designer B. Below is designer A's round-1 report, verbatim.
You now agree on reach (the head reads strata: the surface, each
boundary edge, each vertex). On the inside test's cover you crossed:
each of you moved to the other's spelling (the capsule over the feet,
or the piece fattened by its height). Say whether A's round-1 final
state is one you accept as written; if not, the smallest change that
would make it yours and the argument for it (a case one cover decides
and the other does not, or a cost in the final state). Send the
orchestrator a reply with first line `REST-HEAD-SLIVER R2 B`, ≤40 lines.

---


## Where I stand after reading B

We agree on almost everything, and I move on one point (the spelling of the inside test). I hold on the other (reach), because B's state does not decide the measured case.

**Agreed, independently reached:**
- The head's plane arm asks the wrong question (a chart-oriented box, then a ball).
- The inside test belongs to `cell_region`, as one reading over a connected set, not a second predicate in `part_distance` (B's A1; I said the same under "ownership").
- A budget-stopped head must refuse as a budget, never as `Sliver`.
- Corner sectors, a larger budget, moving the head's end and an uncertified head all lose.
- The two-level ruling is untouched.

**What moved me:**
- *Pointwise, not convex.* B's arm is "feet Inside, and the enclosure of the piece's distance to the carrier within the level". That needs no convexity, so it is not limited to straight pieces. I had kept convexity as the cheap means on flat carriers. B's form is the general one, and convexity is then only how the enclosure happens to be tight on a line or a plane.
- *The cover of the feet* (point 2 below).

**What did not move me:** reach (point 1). B does not answer it, because B's report presumed the EMBEDCORNER edges run over a face's interior. The probe says they do not.

## 1. Reach: B's final state does not decide the measured case

On the junction witness at `269709f2a1` (at rest, `B ∖ A`, 8 of 60 rests `InBand`), every failing edge lies in the end plane z = 0 that both faces end on. Its feet on the other face therefore lie exactly on that face's boundary edge. A foot on a stop is never decided `Inside` at any error, so B's arm (a) never fires. B's text then says "the vertex/boundary-edge arms stay", and those are the arms that fail:
- a line piece against the cylinder face's arc edge gets one foot point of the arc;
- an arc piece against the plane's straight edge gets only the Lipschitz arm.

Both give pieces about 2·(level − d) long. The count I computed for the second shape is about 4,300 pieces at the measured stop, against a budget of 4096.

B's hypothesis for EMBEDCORNER ("curved heads decided only by the Lipschitz arm") is right about the arm and wrong about the cure: making the *face* arm curved-capable does nothing where the feet sit on the trim.

So my final state keeps the dimension-1 reading, in B's pointwise form. A piece is within the level of a boundary edge E where:
- (a) its feet on E's carrier curve are decided within E's span (the foot parameter's enclosure inside the span, past the end vertices' error); and
- (b) the enclosure of the piece's distance to that carrier curve is within the level.

This is the face arm one dimension down. A line and a circle have closed-form feet and distances. An ellipse or a spline edge keeps today's foot point and the Lipschitz arm, and refuses on budget.

On the two measured shapes:
- arc piece against the line y = 1, z = 0: distance r(1 − cos θ), enclosed tightly over a piece;
- line piece against the circle: distance √(s² + r²) − r.

Each reaches the leave in logarithmically many cuts.

## 2. The spelling of the inside test: one reading, and B's cover is the better default

They are one reading: "a connected set of the carrier, each stop's floor to a cover of it past that stop's error, then one station". They differ only in the cover of the feet.
- **B's capsule** covers the feet themselves: the segment between the end feet, plus a reach for how far the other feet stray from it.
- **Mine** covers the feet by the piece itself, fattened by its height: floor = dist(piece, stop) − height.

Mine is looser, and I had not worked out by how much. The 3-D distance from the piece to a stop is √(e² + h²) for in-plane offset e and height h, so my floor is √(e² + h²) − h. That is about e²/2h when e ≪ h.
- At a band-error stop with h at the level, it needs e > √3 bands where the capsule needs e > 1 band.
- That widens the undecided window beside tangent-intersection stops, which is exactly where fillet junctions live.

For a straight piece over a plane the capsule has zero reach and is exact. So I move to B's spelling as the final state.

What I keep from mine is one arm of that cover, not a rival reading: where no bound on the feet's deviation from their chord is in hand (a curved piece over a curved carrier), "the piece fattened by its height" is a certified cover that needs nothing new, since (b) already bounds the height and `NearRun`'s low end already reads edge against edge. `[one-way.readings]` puts the tighter construction into the cover's arm, which is where both belong.

## My final state, whole

1. **`cell_region` decides any connected set of a face's carrier given by a cover and a station.** Step 1 clears each stop's floor to the cover past the stop's error; step 2 is unchanged. The covers are:
   - a ball or capsule for a chart cell;
   - a capsule for an edge piece's feet (zero reach for a straight piece over a plane);
   - the height-fattened piece where no chord-deviation bound exists.
2. **The head has one arm shape at three dimensions.** A piece is within the level of an entity of the face's closure (the face, a boundary edge, a vertex) where its feet on that entity's carrier are decided on the entity and the enclosure of its distance to the carrier is within the level. The Lipschitz arm is the fallback. The station arm and the axis-box plane arm are deleted. The straight-edge and vertex convexity arms are subsumed, or kept as the exact case.
3. **`Split::Rest` carries how its heads ended.** `Sliver` is returned only after a head that finished and a rest read in the band. A head stopped on `Cuts`, or on `Floor` short of a point decided past the level from below, refuses as `Budget` naming the edge.

## Ev, and the sibling row

- **Not a question for Ev.** B and I both read it as a defect in today's means under PR 9619's principle. The README row for `cell_region.rs` is re-worded with the code.
- **The sibling should be the same placement, with three outcomes.** B says to build the cover-to-stop floor once and have both read it. I agree and go one step further: the placement of a piece's feet is the shared object, not only the floor.
  - Inside: the distance is the carrier distance.
  - Outside: it is the boundary distance (exact within the carrier's reach, where the foot is unique).
  - Undecided: between the two.

  The head reads it from above and the rest from below. Two separately built means would be the same fact kept twice.
- **One sentence of `[topology.tiers]` then describes one means of two:** "bounded from below over the face's surface less what is decided outside its trim". Re-wording it is a means change and can land with the sibling's PR, with the PR body saying so. I would not open an `[ev]` PR for it, but it is the orchestrator's call whether that sentence, written after Ev's question on PR 8452, counts as Ev's.

## Still unchecked
- The lens wall, the ruling witness's 136, and the turned `B ∖ A`.
- That the junction heads stop on `Cuts`: inferred from the piece count, since `RestLine` does not carry the head's stop.
- B's 45° chart probe on the taper: not run by either of us. We both expect the head to stop near 1.1e-5.
