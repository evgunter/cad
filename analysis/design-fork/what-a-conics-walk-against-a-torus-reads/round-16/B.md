## For Ev

**Nothing in section 2 is a question for you.** Every part of it now follows from text you have already approved. The PR itself is still yours to sign, because it replaces PR 7523's third decision, and three things in the body you last read have changed:

- **The root step has no near-tangent test.** Your PR 9181 removed it ("the pole's reach does not apply to" a crossing's root's place). So the 17 carriers recorded as refusing under your deferral are not refused by it. Your deferral stands: nothing reads a sign off a double-double value.
- **Every reader takes the conic's own position**, as "Float rounding" already says, so the walk and the store read one value.
- **The 16 values' sum is at `f64`** until the shared double-double type lands; it is recorded as a use on that row.

What newly refuses against main is expected to be nothing. One run is owed to state it as a measured figure, and it will be in the body before the hold lifts.

## For the orchestrator

**1. The pose does not survive main's text.**
- The sentence that would keep it is the one before line 666 of `crates/geom-core/README.md`: the pose's band reaches the rounding reach "where what is decided is singular at that pose and no re-posing removes it (the least turn's pole)".
- The next sentence takes a crossing's root out of that class by name: its place "searched or closed form, is a quotient of this kind … but a re-posing removes it … so the pole's reach does not apply to it".
- DL5.2 then says what the root claims instead: "which root a number stands for, not how near it lies: the number's residual reads zero within the band". `crates/geom-brep/README.md` (about line 1528) admits it "only inside the bracket its search closed on".
- I found nothing in main's text that keeps a steepness test of a root's place. Two things near it do stay, and neither is that test:
  - a touch, where a piece's ends do not stand past the band on opposite sides. The band refuses it, not the rounding reach.
  - a pose on the *monotone verdict*. SCALAR kept one for its composite walk (`slope_lever`), "because 'which root' rests on the monotone verdict" (`work/oneround/log.md`, 2026-12-14 17:24Z).
- The other report's "as you deferred it on 2026-12-16" reads Ev's deferral as ratifying the pose. Ev's words deferred the double-double sign; the pose-or-refuse wording was the PR's.
- The `Interval` window goes with it: with no unplaced root there is nothing for it to bracket. Fork-log row 9181 also records "`Interval` inside an `f64` run" as withdrawn.
- **One thing I under-stated in round 15.** PR 9181 removes the root's *slack meter* too, not only the pose. Main's slack meters hold an estimate of how far the root may lie along the curve against the band; that is a "how near" claim. What replaces it is DL5.2's check: the candidate's residual within the band, with no slope in it.

**2. Under the own read, with the root's place no longer tested, no measured verdict depends on where the body sits; one could in principle (the monotone verdict). The door is not owed by section 2.**
- **What I counted** (the lane's rows at `1ee91f6bf`; v2 pairs each body near the origin and at (−150, 80, 40), 1,416 pairs). Bodies answered near and refused far:

  | state | near only | far only | what refuses the far one |
  |---|---|---|---|
  | main | 85 | 0 | its root-slack meters (`…_sub_root_slack`, `…_root_slack`), all 85 |
  | charge zeroed, no pose (round 9) | 101 | 9 | the same meters, still in that probe (99 of 101, and all 9); a touch (2) |
  | own read, pose | 102 | 0 | the pose's world-sized lever |
  | anchor read, pose | 0 | 0 | (and 17 carriers' roots displaced) |

- **All but 2 placement-dependent refusals in every measured state are a test of the root's place:** a root-slack meter or the pose's lever. PR 9181 removes both. Main is itself placement-dependent on 85 bodies today.
- **What is left after that.**
  - *Readings against the band.* The own read rounds at u·(|C| + |o|), inside the admission floor anywhere in the box. A definite verdict cannot be wrong by placement; which reading lands in the gap can move by a rounding. The 2 touch rows above look like that; I did not trace them. This is true of every read in the kernel.
  - *The residual check.* |δ| at the candidate is about 2e-14 m at 170 m from the origin, against ε ≥ 1e-12. No dependence.
  - *The monotone verdict, in principle.* The slope is n̂(q)·C′. The tube's normal n̂ is formed from q = C(θ) − o, so its rounding is about u·(|C| + |o|)/r. If the conic walk poses its slope verdict against rounding as the composite walk does, that lever carries the world size, and a far body would refuse shallower crossings than a near one. Whether the unit poses it at all is my round-15 question to the lane, unanswered. This is my arithmetic, not a measured row.
- **So: is the door owed, and to whom?**
  - Not by section 2. No measured verdict needs it once the root tests are gone.
  - It becomes owed only if the owed run (point 3) shows bodies whose verdict differs between near and far for a reason other than a band-edge reading. It would then be owed by the walk's lane to whoever owns `Conic` in `geom`, and the store would have to take it too.
  - Until then, file the lane's finding as a row, not a door. `work/oneround/a-conics-point-is-evaluated-from-its-far-centre-not-its-vertex.md` is the nearest home.
- **Where I differ from the other report on the text.** It reads "every reading of where the conic is … is read from that position" as prescribing `(S − o) + terms`. The sentence fixes what is read (the stored point plus the terms), not where `o` is subtracted. `point_at(θ) − o` and `(S − o) + terms` both satisfy it. What binds is DL5.2's check, "its point read against the face": the store reads `point_at`, so the walk does too, or the three store rows fail as they did under the anchor read.
- I agree with the other report that placement-dependent refusal is a defect in kind. The count above says its cause is the root tests, not the read.

**3. The owed run.**
- **State** (the unit's code, one column, beside main at the same base):
  - the conic's own `point_at` and derivatives for value, jet and the 16 values; the store unchanged;
  - torus stepped on `F`; the sum at `f64`; sphere and wall stepping the distance;
  - no pose, no lever, no `Interval` window and no slack meter on any torus, sphere-walk or wall-walk door;
  - a root admitted by DL5.2 alone: a monotone piece whose ends stand past the band on opposite sides, bisected until its own progress stops, the candidate's residual within the band;
  - the sphere and wall first-harmonic arm and the cone's doors as on main, named as still charged.
- **Batteries:** v2 (2,982), v3 (3,426), the 864 edge rows through `curve_face::cross`, the near-gap families (circle, ellipse at centre, ellipse on arc), the three store rows.
- **The oracle:** the polar factor of the stored frame, which PR 9007 makes the definition.
- **The standard: what PR 9181 says a root claims.** A row is right when all three hold.
  1. *Count.* It answers as many roots as the oracle has, paired in order along the curve.
  2. *Residual.* The exact |δ| at each stored root is within the band.
  3. *Which root.* Between each stored root and its paired oracle root the curve stays within the band of the surface, read from the oracle. That is DL5.2's own premise: "the curve between the stored number and the root stays within the band of the surface".
- **On the edge rows,** judge `cross`'s answer by C5 and the end rule:
  - a crossing strictly inside the arc, clear of both ends: that one meeting;
  - an end within ε of the surface: that end's meeting or a refusal, never "no meeting";
  - an arc everywhere beyond Kε: no meeting.

  Count "no meeting with an end within ε" on its own line. It belongs to `work/splice/a-conic-arc-starting-on-a-torus-beside-a-crossing-reads-no-meeting.md`, not to the walk.
- **Position within ε along the arc is a reported figure, not the standard.** Give the number of stored roots more than ε, and more than Kε, along the arc from the oracle's. PR 9181 accepts these; Ev should see their size. The lane's "wrong" column and the anchor column's 17 are this figure, and should be re-labelled.
- **Also report:**
  - against main: answered now refused (by refusal kind, shape, family, tolerance), refused now answered, answered with a different count;
  - the near and far pairs whose verdicts differ, with what refuses. This is the figure point 2 turns on;
  - the near-gap counts and the store rows.
- **It passes with:** no row failing 1 to 3; the store rows passing; on-arc ellipses 40 of 40; and any of main's answers now refused listed as a class with a judgement of whether it is natural geometry.

**My state for section 2, in full.**
- **Read:** the conic's own position through `point_at`, at every reader, with no lever. At `Interval` the frame is the enclosure of its nearest rotation (PR 9007).
- **The store's re-read:** the same `point_at`, as today.
- **Stepped:** `F` on a torus; the distance on a sphere and a wall.
- **The bound:** 16 values of `F` round the turn, summed at `f64`. Recorded on COMB's double-double row as a use.
- **A root:** PR 9181's. No test of its place.
- **In `geom`:** nothing new.
- **Newly refusing against main:** expected none; the run states it.
- **The README sentence:** as in my round 15.

**Still open for the lane.**
- What the conic walk's monotone verdict is decided against, and so whether the `Tol` threading still has a reader.
- What the whole-turn bound does for an arc-held conic whose centre runs off.

**Re-run or taken.**
- No cargo. I counted the near and far pairs in the lane's `round8/v2_base.tsv`, `round8/v2_S0.tsv`, `round6/v2_r2nocharge.tsv` and `r9/v2_{anchor,own}.tsv`, and the far rows' refusal kinds on main (70 torus circle slack, 12 quadric slack, 3 torus ellipse slack) and in the charge-zeroed run (79 torus circle slack, 12 quadric slack, 8 torus ellipse slack, 2 touch).
- The charge-zeroed run still refuses none of main's 1,856 answers and answers 2,381. It kept a slack meter and charged sphere and wall doors, so it is not the state above.
- Main's text I read on `origin/main` at `71ff35a37c`.
- No scratch directory, nothing written to the shared scratchpad; `/home/user/cad` is untouched apart from `FETCH_HEAD`.
