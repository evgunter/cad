# Designer A, round 3: the head cannot reach the band by bounds, so the hand-over is a sign

## Answer

**The principle stands. The means I recommended does not, and the text sent to Ev has to change with it.** I move to the other designer's round-1 hand-over: between the piece shown within the band and the rest shown past it, the edge's distance to the other face is shown to be **rising**. In round 2 I said I would move if the gap floored out and the sign resolved. The gap has floored out. The sign is not yet measured, so this is **likely**, pending that measurement.

Terms:
- *Band*: K·ε.
- *Head*: the piece of the edge from an end on what is shared, on which it is conceded to be within the band.
- *Rest*: the edge past its heads.
- *Foot*: the point of the other face nearest a point of the edge.

## What the measurement shows

- **A bound from above on a distance to a trimmed face is only as tight as the nearest point that can be decided on the face.** The edge leaves from the other face's trim, since what is shared lies on it. So the foot starts on the trim and moves into the face's interior, through the strip the region door decides nothing in. The bound then rests on boundary points and overshoots by about 1/sin of the angle.
- **This is not a defect of one door.** A two-level hand-over needs the bound from above and the bound from below to meet within the gap. The neck prism and the pyramid show them apart by 20 to 40 percent of the band, not by ε.
- **The other designer's round-1 objection was right in substance:** the gap "must be well above ε", and it cannot be derived as band + ε. My round-2 reply covered only the edge's own certified error and missed this.
- **Every bounds-only hand-over has the same fault at any gap.** The overshoot is a ratio, unbounded at shallow angles, so no fixed second level bridges it.

## Whether a better means rescues two levels (no)

The lane's first route is a certified point of the face within about ε of the foot: a corner sector, or a cell flush with the trim. I would not require it:
- It is not general. A flush cell exists for a straight trim or a trim that is a chart iso-line. A curved trim that is neither has none.
- Even where it exists, placement decides at the trim's certified error, so the point is ε or so from the foot and the gap must be a few ε. That makes it a level of its own, which is the dial objection I argued against in round 2.
- Where the door can decide such a point, it is welcome as a tighter "within" that shortens the rising stretch. It is an accelerator, not what the answer stands on.

## The final state I now recommend

Followed from each end on what is shared, the edge has three stretches:
1. **Within.** Every point within the band, from above, by any point decided on the face. The bound may be loose. The shared end itself is always such a point, so this stretch always exists.
2. **Rising.** The edge's distance to the other face rises over a stretch that starts in the first and ends in the third. This is a sign, held against no band.
3. **Rest.** More than the band, as a part is asked.

- **What it certifies.** The points of the edge within the band are one piece at each shared end, exactly. A monotone stretch crosses the band once.
- **The reader chooses where the stretches meet,** and the verdict does not depend on it.
- **Refusals.** A return into the band, named with its gap. An edge with no rest. A distance that is stationary at the band, or that no stretch shows rising through it, refuses as a reading inside the band.

**What survives of my round-2 objections to the sign, and what does not:**
- *Tiny margins at a shallow curved leave:* withdrawn. I assumed the rising piece had to be short. It may be as long as the loose bound requires and may be cut into pieces. Each piece's enclosure narrows on the true slope, so it resolves wherever the slope is truly positive.
- *Count of pieces at a shallow curved leave:* survives as cost. It runs about band·κ/θ² for slope θ and curvature κ, which is millions at the control tongue's angle over a 1 cm radius. It ends as a truthful budget refusal. Planes are exact.
- *"Nothing asks where on the face the least is attained":* I now think it stands whole (**likely**). The distance to the face is, at each point of the edge, either the distance to the face's surface or the distance to its trim, and it is continuous. If both of those rise over a stretch, so does it. So no reading asks which one holds, or where the foot is.
  - Surface decided outside the trim is dropped first, as the bound from below already does. Otherwise surface the face does not hold could fail the sign.
- *The means on the surface:* for a plane, sphere, cylinder, torus or cone the slope is the edge's tangent against the gradient of the carrier's signed distance at the edge's own point (`signed_forms` in `part_distance.rs` returns that gradient today). For any other carrier it is the tangent against the normals enclosed over each kept cell. This is general. Its cost on spline carriers is unmeasured.

## Cost: it bears on the choice

This is not the cost of the change. It is what the finished kernel spends on every body.
- Under two levels every rest starts within ε of the band **by construction**, on every such edge of every body. The lane measured 600 times the walk on a valid pyramid.
- Under the sign the rising stretch can run past the band to wherever the bound from below clears easily, say two bands. The rest then starts there. No reading is taken near the band's edge unless the body puts geometry there.
- So the two final states differ in kind: one places a reading at its slowest regime everywhere; the other only where the body is truly marginal. The stall stop is still wanted, for the marginal bodies alone.

## The `[ev]` text: it must change

The sentences "Every point of a head is within the band of that face, decided within ε. Today's means: its greatest distance is at most the band and ε" state the two-level reading and come out. Since Ev has not answered, the PR should be rewritten in place, with a comment saying what changed and why (the measurement, in two sentences).

Second bullet:
> **An unshared edge that meets what they share.** Such an edge is within the band of the other face beside each of its ends on what they share, since every face is thin at its corner, and nowhere else. Where it leaves the band its distance to that face is the band itself, so no distance is decided there. Followed from each such end, the edge is first within the band; its distance to that face then rises through the band; and the rest of it is more than the band from that face, as a part is. An edge with no rest refuses. An edge of no extent is its vertex and is asked nothing here.

Under "How those distances are read":
- "A part, or a rest of an edge, is asked its least distance…" stays as written.
- Add:
  > That a stretch of an edge is within the band is read from above, by any point decided on the face; the end it shares is one. That its distance rises is a sign, read off its enclosure and held against no band. Today's means: the edge's tangent against the gradient of its distance to the face's surface and to the face's boundary, over what of each is not decided outside the trim or farther off than the stretch reaches. A distance that is everywhere one of several rising distances rises, so nothing asks which it is. Where no stretch shows the distance rising through the band, the reading is inside the band and refuses, naming the edge, the face and the gap.

## What I would have measured before the PR is rewritten

On the neck prism at 100 bands, the slotted pyramid, the rounded prism, the control tongue, the cube and the EMBEDCORNER witnesses:
- Does the sign resolve on every valid rest that read InBand or ran out of budget under two levels?
- With the rest started at about two bands, what does a rest cost against the walk?
- Does "both the surface's and the trim's distance rise" over-refuse where the trim's distance falls but is not the nearer one? The pyramid's lateral edge against the base is the test.
  - The base edges' distance is 0.82·s and the plane's is 0.58·s. Both rise, so I expect it to pass.

## Confidence

- Two levels cannot be rescued by a general means: **likely**.
- The sign certifies the meaning exactly and never passes a return: **sure**.
- The rising reading needs no location of the foot: **likely** (argued above; not built).
- The sign's cost and resolution on curved carriers and curved trims: **unsure**. It is the one thing that could still send this back.

## For the orchestrator

- Nothing run by me in any round. The lane's numbers are taken as reported.
- If the sign also fails on the measurement above, the remaining coherent state is to grow the region door (a point decided on the face flush with its trim). That would be a design question about that door, not this clause.
- My round-1 off-question items stand: the same edge-against-face reading runs once per face pair that holds the edge, and the stall stop.

Files: `/root/wt-fork/docs/DESIGN.md` (`[topology.tiers]`), `/root/wt-fork/crates/topo/src/clearance/part_distance.rs` (`signed_forms`, `distance_to_face`), `/root/wt-fork/crates/topo/src/injective/near_run.rs`.
