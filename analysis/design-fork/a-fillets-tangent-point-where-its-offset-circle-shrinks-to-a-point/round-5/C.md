## For Ev

**The decision.** What a fillet is when its centre is the crossing of two offset curves that are nearly tangent, and whether that changes what you are being asked about the tangent joint.

**Recommendation.** The crossing has two sides, and they need different answers.
- **Half-turn side** (the review's body): the fillet turns so nearly half a turn that its legs do not place it. It refuses, with the band reaching to the rounding reach, exactly as the least turn's pole does. Confidence: **likely**.
- **Small-sweep side** (not in the review; I measured it): nothing of the loop moves. The problem there is not the crossing. It is that fit still reads a place along two curves that agree within ε. Fit's margin should be how far the loop would move if the fillet ended at the leg's end. Confidence: **likely** on the principle, **unsure** on details; nobody has built it.
- **The joint:** my recommendation stands (a selection), with one condition made explicit below.

Terms.
- **Offset curve**: a leg's carrier moved by the fillet radius r; its radius is ρ on a circular leg. The fillet's centre P is a crossing of the two.
- **Crossing angle θ**: the angle at which the two offset curves cross at P. It equals the angle between the fillet's two joint normals, so it is the fillet's sweep (near 0) or a half turn less its sweep (near π).
- **Lens direction**: the direction along both offset curves at P. One rounding of the legs moves P along it by the rounding over sin θ.
- **Rounding reach**: `Tolerance::rounding_reach`; box/reach is 1.97e-4 at ε = 1e-9 and 0.2 at ε = 1e-12.
- **Selection**: `least_turn_selected`'s word for a value "whose rounding no claim consumes".

**Premise check: the review says the loop's shape is right on its body. It is not.** The built circle is tangent to both legs to rounding, which is what the review measured. But on the half-turn side the two joints sit at opposite ends of the arc, and the lens direction is the arc's own apex direction. So the middle of the fillet arc, a point of the loop, moves by the full slide of the centre. On my rows at the unit's head (r = ρ = 30, ε = 1e-12), the built centre stands 96 to 7,102 ε from the exact fillet of its own inputs along the lens, and 0.02 ε across it. The review reports 13 to 32,000 ε. Better arithmetic does not remove it: the exact fillets of two frames' own inputs differ by 240 and 800 ε on the same rows, because the inputs themselves round.

**What I measured on the small-sweep side.** Two nested legs (R = 31 and 11, r = 1) nearly tangent to each other at the corner, so the fillet sweeps 2e-5 to 6e-5 rad; ε = 1e-12; six frames (the review's).

| offset clearance | run past the joint | head, frames A to F | main |
|---|---|---|---|
| 300·K·ε | 100 ε, 300 ε | OK OK **refused** OK **refused** OK | lever refusal ×6 |
| 300·K·ε | 1,000 ε | OK OK OK OK **refused** OK | lever refusal ×6 |
| 300·K·ε | 3,000 ε and up | OK ×6 | lever refusal ×6 |
| 3000·K·ε | 100 ε, 300 ε | OK OK OK OK **refused** OK | lever refusal ×6 |

So the head's verdict changes with the frame here too, on bodies main refused uniformly. An exact model of the same bodies puts the centre and the joints up to 28,000 ε apart between frames and the loop's points 0.03 ε apart. That is the joint's case again: a label moves, the shape does not, and fit reads the label.

**The final state.**

*Half-turn side.*
- **The pose** is the two joint normals opposed: every centre along the lens is a fillet centre and none is the one. It is the least turn's pole in two dimensions.
- **The centre** is decided in three arms, where it is made. Offset curves decided tangent: the one centre on the line of the legs' centres, as today; it is well placed and the same in any frame. Clearance in band: escalates, as today. Clearance decided positive: the crossing's conditioning is decided next, `reach·sin θ − box` on its sign as `least_turn` decides its own, and not positive refuses.
- **Each door** (arc × arc and line × arc) answers one typed refusal there, with one story: the fillet turns so nearly half a turn that its legs do not place it. The lever is the radius.
- **The joints and the fit** inside the conditioned region are as the unit builds them: the centre is within the headroom of exact in any frame, and fit reads the distance between the two centres.

*Small-sweep side.*
- **The centre and the joints** are selections along curves that agree within ε. Nothing refuses for them.
- **Fit** reads no place along those curves. Its margin is the distance the fillet's rim would move if the fillet ended exactly at the leg's end. For a fillet turning less than a quarter turn that is how far the fillet tangent at the leg's end stands from the other leg, read directly, with no crossing in it. Beyond a quarter turn it is the distance between the two centres, the unit's margin. The two agree at a quarter turn. In the model this reading agrees between all six frames to 0.06 ε where the unit's differs by 28,000 ε.
- This is the margin `[intrinsic.epsilon]` asks for: "a distance at which that does or does not hold". A run's length along a leg is not one where the leg and the fillet agree within ε.

**What newly refuses against main.**
- *Half-turn:* every fillet whose sweep is within asin(box/reach) of a half turn and whose offset curves are not decided tangent: within 0.011° at ε = 1e-9, within 11.5° at ε = 1e-12. Main refused some of these through the deleted gate, built others the same in every frame (at ε = 1e-9 the review found the centre within 2.2 ε), and built others differently by frame.
- *Small sweep:* nothing for the centre. Main refused my rows through the deleted gate; they now build wherever fit decides.
- *Fit's window*, for every fillet turning less than a quarter turn: a run past the joint under K·ε·R/(min(R, ρ)·sin θ) no longer builds. That is the class you were told, times 1/sin θ: 1.4 times at a 45° fillet, ten times at 6°.

**Does my recommendation on the joint change?** No, but its condition was not met by the unit, and the sentence should say it. A place is a selection only if no verdict reads it and its rounding moves no point of the body. The joint's place along its leg passes both tests once fit is pointwise. The centre's place on the half-turn side fails the second, so it is claimed and banded. In `[placement.frame]` the proposed sentence stays. In the geom-core README, "Float rounding", the fillet's half turn joins the least turn's pole.

**The corrected sentence for the class.** As the unit is built:
> A nested fillet whose run past a joint is shorter than K·ε·R/ρ no longer builds. Below ε·R/ρ the fillet ends at the leg's end, and the run it drops lies within ε of the fillet's own circle (worst measured 0.041 ε). Between the two it refuses and drops nothing: the run is there, and near ρ's band it stands up to K²ε²R/(2rρ) off the circle (3.78 ε at ρ = 1.2·K·ε).

Under the state above, the window in both sentences carries the further factor 1/sin θ for fillets under a quarter turn, and one class is added: a fillet within asin(box/reach) of a half turn refuses.

**Alternative, ranked second: band both sides at the reach.** One rule, and fit stays as built. It costs every fillet turning less than 0.011° at ε = 1e-9 and less than 11.5° at ε = 1e-12, though their loops are right to rounding. It is also out of step with how a shallow corner is already held: by a levered turn at `Line2::meet`, not by the reach (likely; I read that door's comment, not its body).

**Rejected: a tracker row only.** The head builds these bodies, differs by frame on them, and on the half-turn side emits a loop thousands of ε from the exact one.

**Ratified text to change.** `crates/geom-core/README.md`, "Float rounding": the fillet's half turn beside the least turn's pole. `crates/profile/README.md`: the refusal envelope gains the half-turn refusal; "Enclosing tangency" takes the corrected sentence; the fit's margin is restated as pointwise. DESIGN.md: nothing beyond the `[placement.frame]` sentence already put to you.

## For the orchestrator

**What I ran.** A six-frame probe, `zz_probe_r5_near_tangent_crossing`, appended to `crates/profile/tests/review_s2.rs` in my own detached worktree with my own target directory, through the build slot, with `CAD_TOLERANCE_EPS=1e-12`: on the unit's head `6492acfea621` and on `origin/main` at `991ad00ba9`. Both the worktree and the target directory are removed, the registration is pruned, and `git status` in `/home/user/cad` is clean. Nothing was committed or pushed.

**Kept, safe to delete:** `/root/.local/share/cad-work/designer-7400390b-fillet-lever-k3v9/r5/` holds `gen.py` (emits the probe), `probe_r5.rs` (the emitted test, 84 rows) and `crossing.py` (the exact six-frame model). The same parent holds earlier rounds' scratch.

**What is measured and what is modelled.**
- Measured on the head: the small-sweep table; the built vertices of frames A and E (the intended nested fillet: centre near (30, 3.0e-4), r = 1, sweep 2e-5, same winding as the legs); the half-turn built centres of frames A and E against the exact crossing of each frame's own inputs, own radii included.
- Measured on main: all 84 rows refuse `FilletOffsetLeverTooShort`.
- Modelled only (`crossing.py`, 60 digits, each frame's inputs rounded to `f64`): that the loop's apex moves with the centre on the half-turn side and by 0.03 ε on the small-sweep side; that the pointwise fit reading agrees between frames to 0.06 ε. The model takes the legs' radii as exact, which the door does not (it reads them from the anchors), so its per-frame figures are indicative.
- My half-turn rows did not reproduce the review's verdict flips: all six frames refused at a run of 1e3 ε and all built at 1e5 ε. My anchors sit differently from the reviewer's. I rely on the review's table for the flips and on my rows only for the centre's distance from exact.

**Why the head's centre is so far off in one frame.** `ArcCarrier::offset_circles` hands `Circles::new` a distance already rounded (`norm_squared().sqrt()`), so the clearance `ρ₁ + ρ₂ − d` carries `u·d`, and the half-chord carries that over `2h`. A product form from the coordinates would bring the built centre to its own frame's exact one. It would not bring frames together, so it does not replace the band.

**Not established.**
- The pointwise fit is unbuilt. Open points: which side of the line of centres the anchor's fillet lies on (needed to tell "past both crossings" from "before both"); what a Zero fit emits (the fillet tangent at the anchor, or the crossing's centre with the joint moved; near tangency the second can leave the anchor off the stored circle by ε²R/(2rρ·sin²θ)); the same reading on a straight leg.
- Whether line × line fillets carry the same lever through `Line2::meet`. By the same argument they should; I did not test it.
- The arm in the conditioning. I wrote `box` because what rounds is a position and the review's frames reach 900 m. If the door computes in coordinates local to the corner, the arm is a read of that extent and the band is far narrower. Whoever builds it should settle which, in one place.
- Whether the half-turn refusal should join the envelope or abort the resolve. Near the pose both candidates of the pair are within the band, so I expect both refuse.
- The valued recourse: the radius at which sin θ meets box/reach is a quartic in r in general, linear in the clearance for a lens.
- Reach on the small-sweep side: the corner slides with the centre, and the flatness read already refuses sweeps small enough to flip its sign (reasoned, not run).

**Tracker and PR text.**
- `work/profile/two-offset-circles-crossing-near-tangency-place-a-fillet-centre-unread-by-any-gate.md` is wrong on two points the review names (a body exists; main's gate covered it) and on a third: the lever has two sides and only one of them moves the loop.
- The PR body's "0 verdicts differ between frames" does not hold on either side of this crossing at ε = 1e-12.
- The review's own sentence "the loop's shape is right" should not be carried into the PR for the half-turn body.
- The `[ev]` PR should put the half-turn refusal and the pointwise fit to Ev as part of the same question, since the second widens the class Ev is told.
