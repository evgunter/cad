## For Ev

**Nothing in section 2 is still yours.** Every choice left in it is settled by text you have already ratified: "Float rounding", PR 8299, PR 9007, and the newly-refusing rule of 2026-12-12. The section is the orchestrator's to settle and log. What follows is the state, for the record, with the one figure that is still owed.

**Terms.**
- **The read:** how a reader forms the conic's point relative to the surface's centre `o`. Every distance, sign and root comes from that.
- **Lever:** the size of the numbers the read sums. The pose places a root only where the crossing's steepness clears the run's rounding reach over that lever.
- **Stored point `S`:** the point a conic stores. That is its centre for a conic held at its centre, and a point of its arc for one held on its arc. "Float rounding" says "a conic's position is the point it stores plus two vectors times two functions of its parameter, and every reading of where the conic is … is read from that position."

**The state.**
- **Every reader reads `(S − o) + terms`.** It subtracts the surface's centre from the stored point first, then adds the two vectors times their functions, as the conic forms them.
  - Lever: `|S − o| + |terms|`, plus R on a torus.
  - Its rounding then scales with the local sizes, not with how far the body sits from the world origin.
- **The store's re-read of a root's bracket reads through the same door,** so the walk and the store read one value.
- **The `Interval` read** (the refusal window's ends) takes the same door at `Interval`, with the frame read as the enclosure of its nearest rotation, as PR 9007 says.
- **The root step,** as you deferred it on 2026-12-16:
  - the pose places a root;
  - otherwise the root refuses as a tangency, over the narrowest bracket whose ends read definite at `Interval`.
  - No sign is read off a double-double value anywhere.
- **The 16 values' sum** stays at `f64` for now, recorded as a formula owed a re-posing. It moves to the shared double-double type when COMB's P1 row lands it. No private sixth spelling is added.

**What newly refuses against main.** Measured on the crate with the conic's own world-coordinate read; the local read above should refuse fewer, and its run is owed.
- 104 of 2,982 carriers. All are near-grazes, crossings at stand-offs of 0.1 to 10 µm with sines near 1e-6 to 1e-4:
  - circles running along a torus's tube, mostly on thin tori (R 100 / r 0.01, R 400 / r 0.5);
  - circles in a Villarceau circle's plane;
  - a few winding circles.
- None is answered wrongly.
- By your 2026-12-12 rule these are not geometry someone writes naturally. A tangency someone means is written exact and is caught by the pose; a crossing someone means crosses by far more than 10 µm.

## For the orchestrator

**What moved.**
- **The anchor read as built is unsound:** 17 roots wrong on v2 and on v3, all with the body placed far from the origin. The lane's cause holds: `point_at(0) − o` subtracts world-sized numbers, while the lever assumes `|c − o|`.
  - My round-14 state assumed a local read and a local lever. Its read was not local, so it does not survive as built.
  - The anchor read also loses the on-arc ellipse families (40 → 6 to 10) and turns the three store rows red (Unbracketed: the store re-reads with `point_at`, the walk with the anchor read).
- **The own read is sound** (0 wrong; on-arc 40 of 40; store rows green). It is world-sized, though: its 104 refusals against main include 49 far-placement rows that the near placement answers. I tallied these from the lane's `v2_own.tsv` against `round8/v2_base.tsv`. A read whose refusals depend on where the body sits is a defect in kind, even if it is sound.
- **The local read `(S − o) + terms` is the one "Float rounding" already prescribes**: "read from that position", meaning the point it stores plus the terms. PR 9007 then settles the frame.
- **Ev deferred the double-double arm,** so the 17 near-graze carriers refuse typed. That is already in the body.

**My round-12 condition, every read and the oracle on one curve: settled by main.**
- PR 9007: "the frame means the rotation nearest them …; at `f64` a reader reads the stored axes as that rotation, and at `Interval` the frame is the enclosure of it."
- So the polar-factor oracle is the definition.
- `f64` readers are right to read the stored axes; their difference from the definition sits inside the `f64` floor.
- The probe's `Interval` δ, which widens the `f64` `u_ref` and `v_ref`, is not that enclosure. That is owed.
- With no double-double arm, nothing reads below the `f64` floor except at `Interval`, so the frame difference is covered everywhere.

**Final state for section 2.**
- **Read:** `(S − o) + terms`, at `f64` and at `Interval`, through one `geom` door. Lever: `|S − o|` + the terms' size at the parameter (the larger semi-axis when held at the centre; `|C(θ) − S|` when held on the arc), plus R.
- **The store's re-read:** the same door, with the same `o`.
- **The 16-value sum:** `f64`, with an issue linking COMB's P1 row as its seventh use.
  - The lane's figures: rounding 2 to 31 times past the admission floor on ellipses against nearly closed rings, 0 verdicts moved.
  - It moves to the shared type when that lands. A private double-double here would be the sixth spelling of the thing Ev just made P1 to unify.
  - It reads no sign, so the deferral does not touch it.
- **If the walk must land before COMB,** the risk is a bound understated on such ellipses, with none observed. The alternative is to hold the ellipse-against-torus door until the type lands. That is your call, not Ev's.

**The owed run, and both branches.** Run `(S − o) + terms` (lever as above, store re-read through the same door) on v2, v3, the edge rows, the near-gap families and the three store rows.
- **If** it shows 0 wrong, on-arc 40 of 40, the store rows green, and refusals of main's answers at or below own's 104 (I expect near anchor's 55 near-placement rows, with no far-only rows): adopt it.
- **Otherwise:** adopt own, which is measured sound. Log its far-placement refusals as an issue against the read, and file the door anyway.
- **Either way** the newly refused class is near-grazes, not Ev's under the 2026-12-12 rule.
  - One caveat for the log: at ε 1e-8, thin tori refuse circles along the tube standing up to 10 µm off (1000 ε). That is the edge of "natural". I still judge it unintended: the circle is tilted about 2e-4 against the tube.

**What the tree lacks.** A `geom` door, for example `Conic::offset_from(o, θ)` (with its derivatives) returning `(S − o) + terms` in the conic's own form, plus the lever's two parts. It must promise:
1. **The same position the conic states:** its stored point and its two vectors, with the frame read as PR 9007's rotation (stored axes at `f64`, the rotation's enclosure at `Interval`).
2. **`S − o` formed first, then the terms,** so the result's rounding is at `|S − o| + |terms|`, never at `|S|` or `|o|`.
3. **Generic over the scalar** (`f64`, `Interval`), so the window encloses what the walk reads.
4. **One door for every reader of a point against the conic** (walk, pose, store re-read), listed in `lever_doors.py`.

It does not expose `S` as a bare point, and the disallowed derived `Conic::center` stays disallowed.

It is **not** the frame question. PR 9007 says which rotation the axes mean; this door says where the world origin is subtracted. The door has to honour 9007, but 9007 does not supply it.

**The two new "Float rounding" texts.**
- **PR 8299's sentence** is why there is no double-double sign. It leaves the sum alone, since that holds no bound.
- **"Where an iteration stops":** the root's bisection on δ must stop on its own progress (its bracket reaching ε of arc, or its midpoint equal to an end), never on a count of ulps. The window's doubling from ε/2 stops on a definite read. Neither changes my answer; the landing unit should check its bisection against it.

**Re-run or taken.**
- I tallied the 104 and 69 refused against main by family, tolerance and placement from the lane's rows (branch at `a40f7a82a`, `r9/`).
- Every other figure is the lane's.
- No cargo. My scratch directory is removed. `/home/user/cad` is untouched apart from fetches.
