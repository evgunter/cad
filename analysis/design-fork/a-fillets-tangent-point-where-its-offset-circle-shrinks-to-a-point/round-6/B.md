## For Ev

**Recommendation (likely).** The crossing of two nearly tangent offset curves has two sides, and they take different answers.

- **Half-turn side** (the fillet turns nearly half a turn). The fillet refuses where the crossing's lever passes the rounding reach. This is decided where the centre is made, as the least turn's pole is. All three reports agree on it.
- **Small-sweep side** (the fillet turns nearly nothing). Nothing refuses for the centre's place. Fit reads how far the loop would move if the fillet ended at the leg's end, not a place along two curves that agree within ε.
- **The tangent joint.** The recommendation is unchanged.

I am changing my answer on the small-sweep side. My round-5 state banded both sides through one margin on the crossing angle.

Terms:
- **ρ** is a circular leg's offset radius; the fillet centre P sits |ρ| from that leg's centre O.
- **Offset curve:** a leg's carrier moved by the fillet radius r. P is a crossing of the two offset curves.
- **θ** is the angle at which the offset curves cross at P. It equals the angle between the fillet's two joint normals, so it is the fillet's sweep on the small-sweep side and a half turn less the sweep on the half-turn side.
- **The centre's slide:** one rounding of the inputs moves P along both offset curves by that rounding over sin θ.
- **Rounding reach:** `Tolerance::rounding_reach`, read as a door. Today box/reach is 1.97e-4 at ε = 1e-9 and 0.2 at ε = 1e-12.

**1. What moved me, and whether my round-5 argument is answered.**

My round-5 argument rested on two claims.
- (a) The centre's slide moves the fillet's apex by the whole slide, so it is a shape error. That still stands on the half-turn side. There the two joints sit at opposite ends of the arc, and the slide runs along the apex's own normal. The other two reports reproduce this: 96 to 7,102ε on the crate, and the review's 13 to 32,000ε.
- (b) A small sweep is caught by the corner-turn gate. This is answered and false. One report measured two nested legs nearly tangent at the corner, sweep 2e-5 to 6e-5 rad at ε = 1e-12. The turn gate passes there, because the turn levered by the arm is far above the band. The head's verdict changes with the frame on bodies main refused uniformly. The loop's points move by 0.03ε (an exact model, not the crate), while the centre and joints move by up to 28,000ε. That is the tangent joint's case again: a label slides and the shape does not.

What decides it is a sentence `origin/main`'s "Float rounding" now carries: "A crossing's root's place along its curve, searched or closed form, is a quotient of this kind, its residual over its crossing's sine, but a re-posing removes it: what is decided from that place is asked with none of that crossing's sine in it (DL5.2), so the pole's reach does not apply to it." On the small-sweep side what moves is exactly such a place, and the shape does not move. So the reach does not apply there, once fit is re-posed. On the half-turn side the place is not only decided from: it fixes points of the loop (the arc's middle). No re-posing removes that, so the reach applies. My round-5 single margin would have refused every fillet sweeping under 11.5° at ε = 1e-12 whose loop is right to rounding. It would also have refused what the joint principle all three reports recommend promises only to the ε-contact.

**2. The small-sweep side: what differs between the reports, and the choice.**
- **The difference.** Two of the reports' margins (`4·reach²·g − box²·ρ`, and my `reach·d·h − box·ρ₁ρ₂`) refuse the small-sweep side too: there g, the offset clearance, is small and sin θ is small. Those reports did not mean to; they did not look at that side. The third bands only the half-turn side and re-poses fit.
- **Do the frame-dependent verdicts stand?**
  - Under a band on both sides: no. Every frame refuses, at a price of every fillet with sweep under asin(box/reach): 0.011° at ε = 1e-9, 11.5° at 1e-12.
  - Under the split I now hold: no, provided fit is re-posed. The pointwise reading below agreed across the six frames to 0.06ε in the model, where the unit's centre-distance fit differed by 28,000ε.
  - Under the unit as built (fit reading the centre distance): yes, they stand. That is a defect in the head whichever answer is chosen.
- **What fit reads.** Fit's margin is the distance the fillet's rim would move if the fillet ended exactly at the leg's end.
  - On a sweep under a quarter turn: how far the fillet tangent to this leg at its end stands from the other leg's carrier. On a circular other leg that is |P_A − O_other| − |ρ_other|, where P_A = O + ρ·(A − O)/R is that fillet's centre and A the leg's end. On a straight other leg it is P_A's clearance from the offset line. P_A comes from the inputs with no crossing in it, so the margin rounds at ulps.
  - Beyond a quarter turn: the distance between the two centres, the unit's margin. On the half-turn side the band holds that centre within the headroom. The two readings agree at a quarter turn.
  - Why the switch matters: on the half-turn side the rim gap alone would call far anchors Zero, because the fillet slides along the lens and stays tangent.
- **What Zero then means.** The fillet ending at the leg's end is within ε of tangency to the other leg, and the arc lands on the authored anchor. In band (ε to Kε) it escalates. So both the landing and the escalation window are bounded on the loop by construction.

**3. The final state, both sides.**
1. **The centre.** Placed by `Circles` (the product form on line × arc). The clearance g is decided as today: Zero means decided tangent, one centre on the line of centres; in band it escalates.
2. **Half-turn side** (cos θ < 0, sin θ small).
   - The crossing's conditioning is decided next, `reach·sin θ − box` on its enclosure through the one `Tolerance` door. Here sin θ = d·h/(ρ₁ρ₂) on arc × arc and h/|ρ| on line × arc, h being the half-chord. This is the least turn's shape.
   - Not positive refuses, with one story: the fillet turns so nearly half a turn that its legs do not place it. The lever is the radius.
   - The refusal is an entry for that corner. Near the pose both crossings of the pair are within it.
3. **Small-sweep side** (cos θ > 0). No conditioning. The centre and the joints are values no verdict reads. Their slide moves no point of the loop beyond rounding.
4. **The joints** are P's feet on the carriers. Their place along the legs is promised to the ε-contact, the sentence already before Ev.
5. **Reach** is the sign of P's side of the line from O through the corner, as before.
6. **Fit** is the pointwise margin of §2 on every leg. On a straight leg the fillet tangent at the anchor is P_A = A + n·r.
7. **Each door's answer.**
   - `arc_fillet_trims` refuses the half-turn class typed. It fit-classifies only a candidate whose reach is not Negative; the unit is fixing that.
   - The path doors relay the refusal as a corner entry.
   - Verify sees joints on both carriers to ulps.
   - The `Interval` lane escalates where the conditioning's enclosure straddles.

**4. The corrected sentence for the class newly refused against main.**

> "Newly refused against main:
> (1) a fillet whose leg runs on past its joint by a stretch over which ending the fillet at the leg's end would move its rim by between ε and Kε. This escalates. Below ε the fillet ends on the authored anchor, and the loop stays within ε. In run length the window is K·ε·R/(min(R, |ρ|)·sin θ) for fillets turning under a quarter turn, and K·ε·R/min(R, |ρ|) beyond.
> (2) a fillet turning within asin(box/reach) of a half turn whose offset curves are not decided tangent. Today that is 0.011° at ε = 1e-9 and 11.5° at ε = 1e-12. The rounding of its inputs would move the fillet itself past the headroom.
> (3) a leg whose ρ is within the band of zero: the fillet would be that leg's own circle.
> Newly built: small-sweep fillets on nearly tangent nested legs, which main refused through the lever gate."

The sentence the PR carries today, "every run it drops lies within ε of the fillet's own circle", is replaced. Under the pointwise fit the escalation window's runs are bounded by Kε on the loop by construction. That removes the 3.78ε case the review measured, which came from the centre-distance window near ρ's band.

**5. The decision as put to Ev, if one remains.** On the small-sweep side:
- **Split (recommended).** "A fillet's centre is placed to the reach only where its place moves the fillet itself (a near half turn); elsewhere what is decided from it is asked pointwise." This makes the fillet consistent with the joint principle and with the crossing sentence now on main, and every fillet whose loop is right builds. It costs fit a new reading with two branches. That reading is not yet built; its open points are which side of the line of centres the anchor's fillet lies on, and the straight-leg spelling.
- **Band both sides.** "A fillet refuses wherever its offset curves cross at a sine below box/reach." This is one rule, and fit stays as built. It costs every fillet sweeping under 0.011° at ε = 1e-9 and under 11.5° at 1e-12, though their loops are right to rounding. It also contradicts the crossing sentence now on main and the joint principle.
- **Reversibility.** Either way. Split → band adds one decision; band → split deletes it and re-poses fit.
- **Unaffected.** The joint's `[placement.frame]` sentence is unaffected by this choice and stays before Ev.

**The new "Float rounding" text.**
- PR 9022's "Where an iteration stops" concerns iterations; none is involved.
- PR 8299's sentence ("a rounding bound is not a value a site holds") does not touch the half-turn decision. It reads the run's rounding reach through the one door, as `least_turn` does, and holds no bound of its own.
- The crossing sentence is what moved me (§1).
- The proposed restatement of the admission floor as 32 u of the box diagonal (not ruled) changes only the door's value. At K = 10, box/reach would be about 3.9e-4 at ε = 1e-9 and 0.39 at 1e-12 if the arm stays the box extent: asin(0.39) ≈ 23° of half-turn refusal at 1e-12. The site reads the door and its spelling does not change.

**Confidence.**
- Half-turn side banded at the reach: likely.
- Small-sweep side split with pointwise fit: likely on the principle, unsure on the fit's details (unbuilt).
- The joint unchanged: likely.

## For the orchestrator

- **Nothing run this round.** The small-sweep figures are the other report's, measured on the head at `6492acfea621` with an exact model. The crossing sentence is read from `origin/main` (fetched today).
- **Where the three final states differ.**
  - (a) The small-sweep side, settled above for the split. Two of the reports' margins band it implicitly, and their authors should be asked whether they mean to.
  - (b) The spelling of the conditioning. √(ρ/g) is the near-tangency form of 1/sin θ. I would spell sin θ from the clearances' own `Circles` value, so one formula serves both pair kinds and needs no approximation.
  - (c) The decided-tangent arm: kept as today in all three reports. I still note that its centre may stand about √(g·ρ) from either exact crossing at g within ε. That is a declared tangency, and Ev may want a sentence on it.
- **The pointwise fit is the unbuilt piece.** An implementer should pin two rows:
  - the small-sweep six-frame rows from that report, all agreeing;
  - a nested near-ρ-band row showing the escalation window's loop impact ≤ Kε. The review's 3.78ε case should vanish.
- **Tracker.** `work/profile/two-offset-circles-crossing-near-tangency-place-a-fillet-centre-unread-by-any-gate.md` should be rewritten. A body exists; main's gate covered it; the lever has two sides; only the half-turn side moves the loop.
- **Unchecked.** Whether line × line fillets carry the half-turn lever through `Line2::meet`. Near-parallel opposed legs make a near-half-turn fillet; the turn gate may already decide it, but this is untested.
- No worktree, target or scratch. `/home/user/cad` untouched. This report is also at `~/.local/share/cad-work/designer-fillet-r6-B/round-6.md`.
