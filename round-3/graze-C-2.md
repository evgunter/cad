# Designer C, round two

**My round-one rule beside the rim is unsound: I built a pose where it clears a real loop inside both faces.** B's report is what sent me looking. The principle we all share stands, and the repair combines all three reports: slope decides which cells are excused, and a loop that enters them must be unable to leave. I recommend building that. Wall 4's volume and its run on the repaired rule are still going; I'll send them separately.

Terms as in round one. **Set aside**: a cell the loop can't be in. **Rim patch**: the set-aside cells touching a wall side that stands at the partner face's end.

## 1. What I now hold, and what moved me

A rim cell is excused when all of these hold:
- it touches a side whose whole row is decided at or past the end;
- the wall's slope away from that side is decided positive over the cell;
- **new:** every border it shares with a cell the section may enter is decided past the end. A loop that enters the patch then can't get out of it.

*Why the third condition is needed.* If the row stands under ε below the end, a loop can pass through a rim cell at a depth under ε and then run deep beside it, where the wall doesn't rise. My round-one proof said no loop enters a set-aside cell, which is false there.

*The pose* (measured, ε = 1e-9): row 8e-10 below the end; height −8e-10 + v(2.2e-8 − 2e-4·u⁸); loop centred at (.3, .0195). Every sampled loop point is below the end, and the loop reaches 5.4e-8 deep (54 ε). Round one's rule: **loop-free, wrong**. Repaired rule: declines.

*Soundness, restated.* Either the loop misses the rim patch, and round one's disc argument holds; or it enters the patch, stays there, and lies wholly within ε of the partner face's edge, which D4 counts as on the edge. B's report has this same split. I would still want an adversarial review.

*What came from whom:* the confinement idea from B, the full-length strip from A. I also tried A's full-length condition per cell. It is sound here, but refused two valid klein pairs (14v1 × 4v1 and 5v1) whose rim is partly cleared by distance from the cylinder.

## 2. Attacks

I ran B's at-end rule as I read it, in my own sweep; it is not B's code. I did not build A's window, so A's rows are argued, except where I ran today's reading.

| pose (ε = 1e-9) | truth | B's at-end | A's window | repaired rule |
|---|---|---|---|---|
| the pose above | loop on both faces | declines | no full-length strip, so today's read | declines |
| tangent rim, wall into the face, 8 loop poses | loop on both faces | 3 decline in about 1 s; 5 no answer in 20 s | today's read | 8 decline, about 1 s |
| hooked wall, loop below the end | loop on both faces | declines | A measured: not cleared | declines |
| hooked wall, loop past the end | none on both | **declines** | window read | clears, 1.1 s |
| row ±0.5 ε off the end, wall rising | none | clears | A measured: clears | clears |
| row 5 ε off the end, either way | in band | declines | A measured: refuses at 3 ε | declines |
| wall leaves and returns; graze between, off the face | none | clears | **window is the whole wall; today's read refuses the graze** (that read measured) | clears, 0.05 s |
| graze on the wall's side, on both faces (the PR 5990 case) | none | clears | **still refuses** | clears |
| sphere's pole, wall ε/2 inside | touch on both faces | **clears, if the bound is linear height** | not tried | declines to clear: reads a touch |

**Strongest attack on B:** the at-end test reads height only.
- *It can clear a contact.* At an extreme interior to the face, a height ε deep is √(2Rε) wide, so a touch on both faces clears unrecorded. B's step 4 states the bound as a linear height. B's other windows ("sphere latitude, torus angles") escape this only if measured as arc length and never ended at a pole.
- *It is slow exactly where it must refuse.* Where the wall goes into the face, the ε-deep strip along the rim still counts as at-end, so the sweep tiles it. B reports the same slowness.
- *It refuses valid hooks* when one coarse regular cell spans both the rim and the fold. Finer cells might fix that; I didn't try.

**Strongest attack on A:** I found no pose it clears wrongly, and I think its strip is sound. Its cost is reach and structure:
- a window is one rectangle, so it keeps every off-face graze lying between two places the faces can meet;
- today's reading inside it still refuses on-face side grazes, so Ev's PR 5990 case stays refused;
- it needs C3 and C5 to allow a second domain, certified sub-nets, and an exemption for cut sides.

**In A's favour:** where a real loop lies partly off a face and there is also an off-face graze, A's window can read and place the loop. B's stage and mine decline, and today's refusal follows.

## 3. The rule to build beside the rim: slope, with no way out

- **Soundness:** level with B's on cylinders, by the same argument. The slope test excuses nothing at a wall that enters the face or lies along the bound. It still needs round one's condition that the partner face reaches the bound along an edge at a decided slope.
- **Valid poses it refuses:** a wall leaving the rim tangent to the end plane (z = v²), which B's rule clears. I think this costs nothing real. If the wall is also tangent to the cylinder along the rim, both conditions leave no slope off the rim, so the chart is singular there. If it isn't tangent, φ is regular there and needs no excuse. (Argued, for a flat end met transversally.) All of us refuse a wall that rises along only part of a tangent rim.
- **Cost:** klein's 32 pairs take 0.06 to 0.6 s each, and most refusals 1 to 4 s. The unsound pose above takes 18 s. B's rule is faster on klein (0.01 to 0.25 s) and slower on refusals.
- **Measured:** all 32 klein cylinder pairs clear at ε = 1e-6, 1e-9 and 1e-12. No pose with a loop on both faces clears. Three more loop poses can't be built at 1e-9 (the kernel refuses their charts), so they test nothing.

**If B's rule is preferred,** it needs arc-length bounds that never end at a pole, and a quick exit where the wall goes into the face. **I would not build A's window now;** it could later serve the partly-off-face loops above.

## 4. Final text

**`crates/geom-brep/README.md` C5**, replacing "The interior-loop guard's loop-free stage is that sweep's verdict outside the touches it decides:" (the rest of the sentence stays):

> The interior-loop guard's loop-free stage asks that sweep about the two faces, not the two surfaces: whether a closed loop can lie inside both. The wall is set aside where no such loop can be, and a graze, touch or tangency of the surfaces there does not bear on the answer. Currently that is where the wall is decided past a bound of the partner face's cover, and, beside a side of the wall standing at a bound the face reaches along an edge, where the wall is decided to rise off that side and a loop entering there could not leave. Where the section ends does not bear on the answer either, so the stage does not ask the boundary pass. Its verdict is read outside the touches the sweep decides:

**Same clause**, replacing "The guard clears it where each of those sides bounds the face, and otherwise reads it whole.":

> The guard asks its loop-free stage first, and clears the pair where that proves no loop and each side of the wall not set aside bounds the wall's face. Otherwise it reads this classification, with its refusals, and the whole section behind it.

**`docs/DESIGN.md` [one-way.readings]:** "C3's whole reading of a plane × spline section" becomes "the whole reading of a spline face's section with an implicit surface". B would leave this sentence alone. I'd change it because the stage now serves every implicit partner; it is an example, not a rule, so leaving it is also fine.

C3 is unchanged.

## Confidence

- **Sure, measured:** my round-one rule is unsound; the table's B and repaired-rule columns, as my own implementations.
- **Likely:** the repaired rule's soundness; that slope loses nothing real against B's rule.
- **Not built:** deciding that a bound is reached along an edge (my prototype is told), the W1′ side check, the all-in-band check. All three are needed before this is sound in general. The rim poses are all on cylinders.
