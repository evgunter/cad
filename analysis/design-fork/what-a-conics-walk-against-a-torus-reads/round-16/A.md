## For Ev

**No fork is left in section 2.** The section is one sentence for "Float rounding". You approve it because it is ratified text, not because there is anything to choose between.

**Correction to what the PR says.** The 17 near-graze carriers do not refuse. Your PR 9181, approved 2026-12-14, already removed the steepness test they refused by: "the pole's reach does not apply to a root". A stored root says which crossing it is, not how near it lies. Your deferral of the double-double sign still stands, and no sign is read off a double-double value anywhere.

**The sentence**, as the other report words it:

"What a walk along a conic reads at a point is the conic's own position against the surface, as a distance, and the store and every reader take the same read. On a torus the walk steps the surface's polynomial, formed at the point from that distance; today its fourth-derivative bound comes from 16 values round the turn. Its roots are crossings' roots, and nothing tests their steepness."

**What newly refuses against main:** expected nothing. The run that confirms it is owed, and nothing it could show is a class you would be asked about.

## For the orchestrator

**1. The pose does not survive main's text. I withdraw it.**
- DL5.2 (`crates/geom-core/README.md`, about lines 210–222 on `origin/main`) says that at `f64` "a search for a crossing proves which root a number stands for, not how near it lies". It says the proved enclosure is "the piece of the curve shown to hold that one root and no other (today, a monotone piece whose ends read past the band on opposite sides)".
- "Float rounding" (about line 661–666) says a root's place "is a quotient of this kind, … but a re-posing removes it … so the pole's reach does not apply to it".
- Fork-log row 9181 records Ev's approval: "no steepness test of the root's place in any door"; `Interval` inside an `f64` run withdrawn.
- Nothing in main's text keeps a near-tangent pose at the root step. My round-15 "the pose places a root; otherwise … `Interval` bracket" was the PR's pre-9181 wording, and I carried it over without checking main.
- **The root step now:**
  - the walk proves a monotone piece whose ends read past the band on opposite sides;
  - bisection closes on two adjacent floats, or a longer bracket where the band decides an end;
  - the stored number is admitted inside that piece, with its residual reading zero within the band;
  - a decision about the root against a feature (an end, a trim edge, another root) is asked of the model without the crossing's sine, as DL5.2's last paragraph and C5's end rule have it.
- There is no lever, no reach, no `Interval` window and no charge.

**2. With the pose gone, no verdict depends on where the body sits. The door is not owed. I withdraw it.**
- **Where the 49 came from.** All 104 of the own read's refusals of main's answers are `Tangency` from the pose, and the 49 far-only ones come from its world-sized lever. With the pose gone, that mechanism is gone.
- **The verdicts that remain are all decided past the band:**
  - the clear test (a value's margin);
  - the monotone test (the least slope over a piece);
  - each bisection end's sign;
  - the residual check at the stored number.

  Under the own read their inputs round at about `u·|world|`, at most `u·box`. The admission rule already admits exactly that rounding inside the headroom: a run is admitted only where the rounding reach covers the box. So moving a body within the box can change a verdict only inside the band's gap, which every placement refuses alike.
- **What still moves with placement** is where in its piece the stored number lands. 9181 says the stored number does not claim that.
- **The 16-value sum** forms `F` from `δ`, so its rounding scales with `F`, not with the world.
- **So `point_at` and its derivatives serve the state**, and the store's re-read already uses them.
- **No one is owed `Conic::offset_from(o, θ)` now.** If a later lever needs a local read, it must promise what I listed in round 15: `S − o` formed first, the conic's own terms, one door for walk and store. It is not PR 9007's frame question.
- **I concede the other report's reading of point 2.** My "a read whose refusals depend on placement is a defect in kind" was true of the pose, not of the read.

**3. The owed run: I agree the other report's specification, with two additions.**
- **State:** the own read through `point_at`; no pose and no `Interval` window; the `f64` 16-value sum; sphere and wall walk doors on the same root step. The first-harmonic arm and the cone stay out, still charged as on main.
- **Batteries:** v2 (2,982), v3 (3,426), the 864 edge rows, the near-gap families (circle, ellipse at centre, ellipse on its arc) and the three store rows.
- **Judged by DL5.2 and C5, not by position within ε along the arc:**
  1. Root count per arc against the oracle.
  2. **Addition:** the oracle's root lies inside the monotone piece the walk proved for each stored root. That is the enclosure DL5.2 says is proved, and it is the check that "which root" holds.
  3. Each stored root's residual reads zero within the band.
  4. On the edge rows, `cross`'s answers against the arc's ends by C5 and the end rule: a meeting at an end whose point lies within the band of the surface, or a refusal, never "no meeting".
  5. **Addition:** decided-to-different against main is 0. Every answer main gives that the state refuses is listed by family, shape, tolerance and placement. Expected: none.
- **Position within ε** is reported only as information.
- **The anchor column's 17 "wrong"** were judged by position. Re-score them by points 1 to 3 before anything quotes them as wrong. Their real lesson stands: `point_at(0) − o` was not local, and its lever assumed it was.

**4. One question I share with the other report, for the lane.** What is the conic walk's monotone verdict decided against? If it reads the rounding reach, the `Tol` threading (57 signatures) still serves the walk. If not, say what it serves now.

**Sources.**
- No cargo. I read `origin/main` (`crates/geom-core/README.md` DL5.2 and "Float rounding") and `docs/DESIGN-FORK-LOG.md` row 9181.
- The refusal counts are my round-15 tally of the lane's `r9/` rows; every other figure is the lane's.
- No scratch directory. `/home/user/cad` is untouched apart from fetches.
