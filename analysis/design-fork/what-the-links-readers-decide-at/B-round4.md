## For Ev

**Position now (likely):** a sentence is owed. Moving a reading from one apex to another a tie away involves two separate things: one changes the margin, the other changes the lever. The existing text licenses the margin part but not the lever part. I withdraw "no sentence" and take the other report's wording.

**Ray against a plane.** A ray leaves apex `q` along unit direction `u`; its reach `r` is read at `q` and known in `[r_lo, r_hi]`. The plane passes through the cone's point `p` with unit normal `n`, and `|q − p| ≤ g`.
- Truth: the sign of `n·(q − p) + t·(u·n)` at the arm `t`.
- What the code decides: `t·(u·n)`, a unit quantity times the arm.
- So `g` enters in two places, as two separate acts:
  - **Margin.** The term `n·(q − p)` is a length within `±g`, factor 1. It is an offset carried by the reading itself.
  - **Arm.** The arm is the lesser of the ray's extent and the plane's. Those two are read from different points (`q` and `p`), so they must first be brought to one point. Seen from `p`, the ray's far point lies in `[r_lo − g, r_hi + g]` by the triangle inequality. So the lever's bounds widen by `g`, factor 1, on each side.

**Ray against a ray.** Ray 1 leaves `q1` along `u1`; ray 2 leaves `q2` along `u2`, in the plane with normal `m`.
- Truth: the sign of `t·((m×u2)·u1) + (m×u2)·(q1 − q2)`.
- **Margin:** at most `|q1 − q2| ≤ g1 + g2`. Each origin moved to `p` charges its own distance once; with both a tie off `p`, that totals twice the tie.
- **Arm:** each reach widens by its own distance when placed at `p`, before the lesser of the two is taken.

**(a) Which existing code is which act.**
- `EdgeReach::placed_at` does both acts. It widens the bounds by `g`, and through `PlacedReach` and `gap_to` it carries `m ± gap` into every decision.
- `Reading::tied` does only the margin act. Its twice-the-tie is a bound on the pairwise gap `|q1 − q2|`: the same act as `placed_at`'s margin part, sized by the worst case rather than measured.
- So there are not two rules for one act. The two acts each need a rule, and one site applies only one of them. In the agreed final state each reach goes through `placed_at`, and the tie's slack is the gap that call measures. That leaves one rule per act.

**(b) What the existing sentences license.**
- "A length that is the reading itself (a residual, an offset, a stand-off) is the margin" licenses the margin act as written.
- Nothing licenses the arm act:
  - "Any point is sound provided the datum and its lever are read at the same one" requires one point.
  - "The turn between two directions out of one point" assumes one point.
  - Moving a lever to another point, and what that does to its bounds, is in no sentence.
- My round-3 "no sentence" missed the arm act.

**(c) A sentence.** It goes after the sentence ending "holds its region, not a lever.":
"A lever read at one point serves a verdict read from another once its bounds are widened by the distance between the two, and a datum read at the first is sound at the second only where the reading charges that distance, in metres."
- This is the other report's wording; it names both acts with factor 1 for each datum moved.
- Twice the tie stays valid as a bound for two moved data, so the sentence does not contradict `Reading::tied`.
- The sentence is agent-written and binds future work, so it waits for your sign-off.

## For the orchestrator

- **What moved me.** Writing the reading out showed a second place `g` enters: the extents compared for the lesser arm are read at different points. My round-3 test only looked at the margin term.
- **Checked.** `geom_brep::extent::EdgeReach::placed_at` and its doc: it widens by `g` and keeps both points, and `read_off` decides `m ± gap`. `Reading::tied`'s doc: twice the tie, no lever change.
- **Not checked.** Whether the link's unit should replace `Reading::tied` with `placed_at`'s measured gaps, or keep twice the tie as a bound. Either satisfies the sentence; measured gaps refuse less. That choice belongs to the unit, not to Ev.
