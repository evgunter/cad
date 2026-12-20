## Designer B, round 4: two levels or a sign at the leave

### Answer (likely)
**I hold the two levels. The other report does not move me.**
- Its case against two levels rests on one claim: that a bound from above overshoots "by a ratio, unbounded at shallow angles". That holds only where the nearest decided point is a boundary point far from the foot, which is what placement's band margin forces today.
- Once placement decides at the trim's certified error (PR 8521 item 1: approved, unbuilt), the overshoot is quadratic in a short offset and has nothing to do with the angle.
- Its cost argument rests on a 600× that this same missing mend contaminates.
- The sign does not escape the mend either (point 4 below).

What would move me is a measurement, given in section 4.

Terms:
- *Band*: K·ε.
- *Foot*: the point of the other face nearest a point of the edge.
- *Head*: the stretch from a shared end within band + ε.
- *Rest*: the edge past the cut, more than the band away.
- *Overshoot*: the upper bound minus the true distance.

### 1. What moves me, and what it answers
- **Not moved.** Both of the other report's reasons for leaving two levels have answers:
  - *"A flush cell is not general."* True, and it is not needed: see 2.
  - *"Even then the point is ε from the foot, so the gap is a few ε, a dial."* This treats the overshoot as linear in the point's offset. A point q decided on the face lies on the surface. Offset laterally by δ from the foot at distance d, it overshoots by about δ²/(2d). With δ ≈ ε at d ≈ band that is ε/20, well inside the gap.
- **What it does answer of mine.**
  - My round-1 note that a two-level gap "must be well above ε" was about the edge's certified error; it is not this. I conceded it in round 2, and I still do.
  - Its point on cost is the only new argument, and it is a fair one in kind (3).
- **Something it adds that I accept.** The sign can avoid locating the foot, by reading the face's surface distance and its trim distance as two rising functions. Sound as stated, but see 4.

### 2. Is the mend enough? Yes, for any trim (likely), with two caveats
- **What is needed.** At the cut, d ≈ band + ε/2 and the head allows an overshoot of ε/2. So we need a decided point within δ ≤ √(d·ε) ≈ √(band·ε) ≈ 3e-9 m of the foot. Let t be the foot's distance from the trim.
  - **t ≤ δ:** the nearest trim point is within t of the foot. Trim points are already decided on the face. Overshoot ≤ t²/(2d) ≤ ε/2.
  - **t > δ:** take a cell around the foot with radius r < min(δ, t − certified error). Under the mend its ball clears the trim by the certified error (≤ ε < δ), so it is decided Inside. Its centre station is within δ of the foot.
  - The two cases overlap, because δ > certified error. Refinement runs toward one foot, so it costs about log(size/δ) halvings, not "length ÷ gap" along the trim.
  - Curved trims are covered: the ball's clearance already reads arcs (`arc_distance_floor`), and only its margin changes. Curvature adds O(κδ²) to the overshoot.
- **Caveat a (unsure).** Chart singularities: the ball's test against the singular set has its own margin, which I have not read.
- **Caveat b (likely; the real cost of the head).** The bound is taken over a piece of the edge, so the foot moves along the piece. Near the cut, a piece must be short enough that its ends' overshoot stays under the head's margin m: a length of about √(8·d·m). At a shallow leave (slope θ) that gives roughly 1/θ pieces over the head's last stretch.
  - On a plane an exact height bound removes this. The control tongue was measured cheap, consistent with that.
  - On a curved face it is unmeasured.
- **Do the sign designer's reasons survive?**
  - *Generality* does not survive: no flush cell is needed.
  - *Cost* survives only as a measurement question (3).

### 3. Does cost decide? Not on the present numbers
- **What a rest costs, in my estimate.** A rest's lower bound refines as about length ÷ (gap − band) (prototype M6). Along a rest that rises at slope θ from a starting excess g₀, the pieces come to about ln(L·θ/g₀)/θ.
  - Two levels start the rest at g₀ ≈ ε/2. The sign starts it at about one band.
  - The difference in count is a factor of about ln(band/ε)/ln(L·θ/band): a few times at most, not hundreds.
  - So the difference *inherent* to two levels is a log factor (likely; not run).
- **Why the 600× does not measure the final state.** Today placement keeps a band of unplaced surface outside the trim. A rest starting at band + ε/2 near the trim then has its bound from below stuck at about gap − band, so it runs to the budget. That is the slot row's window. The pyramid's rests left undecided at the budget fit that.
  - The part ask alone already costs 20–30× the walk (filed). So about 20× of the 600× is unexplained, and the window is the candidate.
- **The sign pays elsewhere.** Its own estimate for a shallow leave over a curved face is about band·κ/θ² pieces. That is worse than two levels' 1/θ there.
- **So cost bears on the choice, as a property of the final state.** But neither option's final state has been timed, and its direction is not settled.

### 4. The sign also needs the mend (likely)
- "Both the surface's distance and the trim's distance rise" reads the surface *less what is decided outside the trim*.
- Without the mend, a band of surface past the trim stays kept. An edge leaving over the trim approaches that surface continued, so its "surface distance" can fall while the true distance (to the trim) rises. The sign then refuses a valid leave.
- So the sign does not escape placement's margin. It needs the same mend, or an extra rule that drops surface past the trim. The pyramid's lateral edge is the test; the other report names it.

### 5. What would settle it
Run it with placement at the trim's certified error (the lane's switch), on: the cube, the neck at 100 bands, the slotted pyramid, the control tongue, the rounded prism and the three EMBEDCORNER witnesses.

1. **Two levels, mend on.** Does every valid rest clear?
   - *Moves me to the sign:* a valid rest still reads InBand while a decided point lies within √(band·ε) of its foot. That would mean the overshoot is not what I derive.
   - *Also moves me:* the door cannot decide such a point on a general trim: a pole, or a certified error near ε at a slant.
   - *Holds me:* everything clears.
2. **Cost, mend on.** Time each rest started at band + ε/2 and again at 2 bands, and give the head's own time separately.
   - *Holds me:* the ratio of the two rest times is a small constant, under about 5×, and the whole ask sits within the part ask's existing 20–30× of the walk.
   - *Moves me toward the sign:* the ratio is ten times or more on ordinary bodies (the cube, the pyramid), *and* the sign's rising stretch costs less than the time saved on the same edges.
3. **The sign, both with the mend and without it.** Does it read positive on every valid rest above? Does it over-refuse the pyramid's lateral edge without the mend (point 4)?
   - If it fails without the mend and passes with it, the mend is common ground, and the choice comes down to cost (item 2) alone.
4. **Where a rest's time goes.** Pairs spent in the trim's fringe against pairs spent along the edge.
   - Mostly fringe confirms the window.
   - Mostly along the edge at the start makes the ε margin itself the cost, and moves me.

### For the orchestrator
- Nothing was run by me in any round. This rests on a reading of `cell_region.rs` (`clear_as`, the band margin), `part_distance.rs`, and the PR 8521 log entries.
- The `[ev]` text should not change until item 1 above is in. If the mend clears the valid rests, the text as sent stands.
- Whatever is chosen, the placement mend is owed. It is ratified, unbuilt, and as far as I found carried by no unit; the nearest is the P2 slot row. Both final states need it.
