# Designer A, round 4: the ground I moved on in round 3 is answered; the choice now rests on one measurement

## Answer

**The other report is right on the point that moved me, so I withdraw the round-3 move.** My ground was that no general means gives the head a tight bound from above. That was wrong: the bound's overshoot is second order in how far the decided point lies from the foot, and I treated it as first order. With that gone, my round-2 reasons for two levels stand again, and the text at Ev stays as it is. **Lean: two levels, likely, conditional on the lane's re-run.** One reason from the sign's side survives and is worth measuring; it is at the end of section 2.

Terms:
- *Foot*: the point of the other face nearest a point of the edge.
- *The mend*: placement decides at the trim's certified error in both steps (PR 8521 item 1; approved, unbuilt).
- *c*: that certified error, at most ε.
- *d*: the edge point's distance to the other face.

## 1. What moves me, and which of my round-3 arguments it answers

- **"A flush cell is needed, and a curved trim has none": answered.**
  - A point decided on the face at lateral offset δ from the foot bounds the distance by √(d² + δ²), an overshoot of about δ²/(2d).
  - At the cut d is about the band, so an overshoot of ε/2 allows δ up to about √(band·ε), three ε at the default.
  - A ball around the foot that clears the trim supplies such a point; where the foot is nearer the trim than δ, a trim point does. Neither needs a cell flush with anything, so trim shape does not enter.
- **"The point is ε or so from the foot, so the gap must be a few ε": answered by the same arithmetic.** An offset of ε costs ε²/(2·band), a twentieth of ε.
- **The lane's 1/sin overshoot is explained.** It is the first-order case: the nearest decided point was about a band away laterally, the same size as d. That is placement's band-wide margin, not a property of bounds from above.
- **"The sign also reads placement": taken in part.** It needs outside cells dropped too. It needs them at margins of about half a band, so it is far less sensitive to the mend. That is robustness, not independence.

## 2. Is the other report's claim right? Likely yes, with one exposure it does not cover

- **A decided point within √(band·ε) of the foot exists for any trim once the mend is in: likely.** I checked the arithmetic and did not read `cell_region.rs` again. The other report's own doubt at poles and apexes stands.
- **Generality as a reason for the sign: does not survive.**
- **"Every rest starts within ε of the band, by construction": survives as a fact, not as a decisive cost.** If the bound from below is no longer stuck beside a trim, the rest's first pieces refine geometrically away from the cut. My round-1 estimate was a logarithm for steep leaves and a square root for shallow curved ones. The 600× figure was measured with the fringe window open, so it measures neither final state.
- **The exposure that survives: the gap competes with the trim's certified error, from below.**
  - Take an edge leaving over surface that lies just *outside* the other face's trim. The cover keeps a fringe of that surface about c wide, which lowers the bound from below by up to about c.
  - The rest must clear the band with only ε/2 of room. So it clears where c is small against ε, as on exact lines and arcs, and may not where c is a sizeable part of ε, as on a fitted intersection edge.
  - This is the "edges whose certified error is near ε floor out" point from the other designer's round 1. The mend does not remove it. The sign's margins do.
  - If it bites, the remedy within two levels is a means, not a new principle: the head's level stands beside the trim's own error. The clause already does this for the order-two depth ("held within ε on its own, beside the error of the shared edge … the two are not summed").
  - I expect that to suffice. It is unmeasured.

## 3. Does cost decide between the final states?

**Not on the present numbers.** Run-time cost is a property of the final state and could decide. But the other report is right that the measured cost includes the defect the mend closes. My round-3 statement that two levels place every rest at the slowest regime "by construction" is true of where the rest starts. It says nothing about what that costs once the bound from below can resolve there. It decides only if it stays large with the mend in.

## 4. What would settle it, and what would move me

The lane's plan is the right one: the mend behind a switch, the same table, where a rest's time goes, and the sign on any rest that still fails. I would add two things:
- **One fixture with a loose trim:** an edge leaving over the outside of a face whose trim has a certified error of 0.3ε to 0.5ε. This is the exposure in section 2. Every body in the present table has exact trims.
- **Head time near the cut, reported separately.** The heads measured cheap so far, but with loose points. A tight bound needs a descent toward the foot for each piece near the cut.

**I stay with two levels if, with the mend in:**
- every rest of every valid control clears: the neck at 100 bands 48 of 48, the slotted pyramid, the cube, the control tongue, the rounded prism, the EMBEDCORNER witnesses;
- the neck at half a band still refuses at the pair, named;
- the loose-trim fixture clears, as built or with the level standing beside the trim's error;
- rests and heads together cost a body within about ten times its walk, with no rest ending at the budget on a valid body.

**I move to the sign if, with the mend in:**
- a valid body's rest still reads inside the band or ends at the budget, the time is in the first pieces beside the cut and not in a remaining placement defect, and the sign reads positive on those rests; or
- the loose-trim fixture refuses and can be passed only by a level well above ε, since that would then be a threshold of its own; or
- rests stay a hundred times the walk or more on ordinary bodies.

**If both readings fail on the same rests,** the question is the region door's, not this clause's.

## Final state, restated

- **Principle:** the edge is within the band of the other face beside each of its ends on what is shared, and nowhere else. Agreed in every round.
- **Hand-over:** two levels. The head is within the band decided within ε; the rest is more than the band; nothing locates the cut.
- **Text:** the round-2 text, as it stands in the `[ev]` PR. No change to the diff.
- **PR body:** add that the head's bound relies on the placement mend approved on PR 8521, and that the lane's refusals of valid controls were measured without it.
- **Sequencing:** file or find the mend's unit and stack `embed/rest-of-an-edge` on it, as the other report proposes.

## Confidence

- Overshoot is second order, so a ball around the foot suffices: **sure** as geometry; **likely** as what the region door will deliver.
- Two levels clear the present table with the mend in: **likely**.
- The loose-trim exposure is real: **likely**. That a level beside the trim's error closes it: **unsure**.
- Cost with the mend is a small multiple of the walk: **unsure**.

## For the orchestrator

- Nothing run by me in any round.
- The two reports crossed in round 3 because each took the other's earlier side. On the argument as it now stands we agree on the principle, the text and the mend as the first step. What differs is only how much weight the loose-trim exposure deserves, and the fixture settles that.

Files: `/root/wt-fork/docs/DESIGN.md` (`[topology.tiers]`, `[tolerance.measure]`), `/root/wt-fork/crates/topo/src/cell_region.rs`, `/root/wt-fork/crates/topo/src/clearance/part_distance.rs`, `/root/wt-fork/work/embed/log.md`.
