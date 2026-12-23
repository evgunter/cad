# Review of PR 9984 at `cf598fb766bc48120f1dd2e2fd2a6f84ac47f162` (FULL + style lane)

**Verdict: APPROVE-WITH-FIXES.** The direction is right, and I found no MAJOR. Two poses that main answers now go wrong: one refuses real booleans (F1), one makes the section value say "empty" (F2). A user-facing sentence now states the opposite of what the code does (F3).

**Merge condition.** The PR is a draft, so hosted CI has not tested this code. At the head, `gate ok` is green over `success skipped ×13` (test, lint, interval, slow and demos all skipped). The run at `57f3d37ef3` was cancelled. The verdict rests on the PR body's local runs until a ready-for-review run is green.

## Findings

**F1 — MINOR, fix or rule on it before merge. DEMONSTRATED (public booleans, main against head).** An in-band mirror station refuses a pair that main builds.
- Pose, at metre size: cone `tan α = 2` with its apex at the origin, as a frustum over `y ∈ [0.1, 3]`; coaxial pin `r = 0.5` over `y ∈ [0.2, ≈0.861111]`.
- The region's padded ball then ends 2 to 11 ε from the mirror plane `y = −0.25`, where neither body has any material.
- Main builds all six ops. Head refuses all six with `Escalated{coc_station_reach}` in 4 of the 9 placements I tried (region end offset by k = 5, 13, 16, 21 ε). It builds at k = 0, 1, 11.5, 23 and 40.
- Exact coincidence builds only because `sweep_pad` is 12 ε against an escalation edge of 10 ε.
- The refused set is about 18 ε wide, so it is rare. The PR body discloses the escalation in general terms, not that a boolean main builds now refuses.
- See claim 4 for the contract I would choose.

**F2 — MINOR. DEMONSTRATED (`pair_section`, main against head).** The drop can lose a section on a near-coaxial narrow cone.
- `cones.rs:455` says a left-out circle is "a claim that the section has none there, which holds because the whole circle lies in the plane at its station". That is true of the minted circle, not of the two surfaces' section.
- With the axes `d` apart in band, the true section spans stations `±d·cot α` about the circle.
- At `α = 1e-3`, `R = 0.1`, `d = 0.8 ε`, a point on both surfaces (residuals under 1e-3 ε) stands 400 ε inside the region. Head returns `Counted([])`; main lists the circle.
- In a 400,000-pose fuzz this happened 3 times at head and never on main.
- By inspection no current caller is harmed. A boolean's region is the ball about a box, which overshoots the box's faces along the axis by far more than `d·cot α`. The offset lane holds its edge inside the ball. The value itself is still silently wrong, on the side the PR calls safe.
- The margin the drop lacks is the already-computed `(d + swing)·cot α`.

**F3 — MINOR, fix. BY-INSPECTION.** `intersect.rs:291-293`, the `PairRoute` note for cone × cylinder, says each circle is "listed where its station is inside the region's reach from the apex, whether or not the region holds it". That is the reading this PR removes. It is a shipped string.

**F4 — MINOR (test gap; the hole predates the PR). DEMONSTRATED (mutants).** Reading `separation_swing`'s greatest at `hi` alone, or at `lo` alone, leaves all 283 selected `geom-brep` rows green (section, cone, cylinder, locus, one-sum and parallel suites).
- The `hi`-only mutant serves circles 1.15 ε or more off the wall.
- The PR rewrote this function and made the window one-sided, so it should pin both ends.
- `the_swing_reads_both_ends_of_the_window` in my probe file kills the `hi`-only mutant. I did not run it against `lo`-only.

**F5 — NOTE. DEMONSTRATED (in-crate probe).** "Never short of the region, so a wrong one only widens the swing" (`intersect.rs:2191`) is false for `Reach::Face` with an antiparallel axis.
- `below` and `above` belong to the face's own axis. `range_along` does not swap them for `−dir`, and the lesser-of-two then picks the short reading.
- Worst shortfall was 0.53 ε. No production path hands a `Face` or a `Measured` to `parallel_swing`, but `Reach::of_face`, `CylinderCylinderPose::decide` and `route_pose` are public. The old symmetric lever did not have this hole.

**F6 — NOTE. BY-INSPECTION.** `work/hone/cone-cylinder-levers-…:36-38` says the offset lane reaches the function "over the moved edge's ball". It also reaches it through `pose_route` → `route_pose`, over the OLD edge's region.

**Off-target, predates the PR. DEMONSTRATED (identical on both trees).** The offset lane picks the mirror nappe's circle.
- A cone face between cylinders of 0.3 and 0.6, `tan α = 1`, moved by `d = −0.27`: the true moved body exists, yet it refuses `VertexDisagreement{gap: 0.6}`.
- The gap is the distance between the two nappes' circles. `nearest` compares against the old edge's middle, which the move leaves on the mirror side of the new apex.
- 564 of 3,780 offsets tried ended in `VertexDisagreement`; I did not check that all have this cause. Worth an item.

## The numbered claims

1. **Holds for what production passes; fell for `Face`.** I ran 40,000 random poses per variant at scales 1e-3, 1 and 1e3, against the true variation over sampled region points.
   - Worst shortfall was 1e-4 ε for `Ball`, `Region`, `Measured` and same-sense `Face`, and 0 at `Interval` (`Ball` and `Measured` only).
   - The missing foot floor does not matter: stations along the axis are what move the gap. Antiparallel `Face` fell (F5).
2. **Fell for the section value (F2); held for the offset lane.**
   - 3,780 cone and cylinder offsets (`tan α` 0.1 to 8, three radius pairs) end in the same outcome kind on both trees.
   - I could not build the "refuses earlier as `NoBranch`" pose. `moved_region`'s slide is `δ/sin α`, doubled, which always covers a cylinder move's station shift `δ·cot α`. For the cone moves that cross the nappe, the vertex check answers first.
   - Were `NoBranch` reached, its text ("no longer meets the neighbour there") would be false for such a pose, where `MovedEdgeOffRegion`'s is true.
3. **Held.** A kept circle still passes `placement`, lies on both surfaces, and is what main listed. No reader I followed takes a listed circle as proof that the region holds it.
4. **It is a regression against main (F1), and I would choose the other contract: keep the circle in band.**
   - Admission is a choice of what to list, not a decision about the pair. `placement` says exactly that and reads in-band as across.
   - Both answers are sound, since the swing over a further 10 ε of stations is negligible. The PR already keeps at `Zero`, so escalating between two outcomes that are both safe buys nothing.
   - With in-band kept, only `cone_cylinder_station_reach_is_the_admission_criterion`'s third row goes red. A poisoned margin must still escalate.
   - C5's "in-band escalates" speaks of the coaxial degeneracy, not of this row. If you read it as covering this row, it is a question for Ev.
5. **Held.** The worst minted circle over 400,000 poses (off-axis, one-sided, near-coaxial, scales 1e-3 to 1e3) stands 0.99999 ε off the cylinder.
6. **Held.** The swing was bit-identical in both orders in 200,000 poses. The mutants "greater of the two" and "one order only" both survive, because for `Ball` and `Region` the two readings agree to second order. The lesser-of-two gives exact symmetry, not tightness.
7. **Held**, with F1 as an under-stated instance and F2 undisclosed.
   - Every class that moved in the 400,000-pose differential is one the body names.
   - 180 boolean runs (3 scales, at home and far off, 5 poses, 6 ops) and 192 offsets at the same three scales match main to the printed digit. The metre-scale volumes I checked by hand match closed forms.
   - Large scale for bodies was 1e2: at 1e3 these bodies leave the session box.
8. **Held.** Both aperture guards' `Zero` and in-band sides, the tilted route and the station-past-reach refusal are pinned in `intersect_table`. What went was the two-sided extent, which no longer exists.

## Verification I checked

- Both heads the body lists exist. `57f3d37ef3` → head changes only the item's header.
- `f2edccefda` → `57f3d37ef3` is not text only. It merges main, including `geom-brep` and `step-import` source, so the sweep and step-import runs do not cover the merged tree.
- `sweep` at head, cone/coaxial/offset/parallel-cylinder rows, slow ones included: 192 passed, 2 failed. An earlier partial run failed 2 more.
- All 4 fail on main with the same messages. One is my harness (tolerance committed once per process). The other three are red on main and not this PR's: `an_hourglass_touches_at_the_apex_alone`, `the_body_two_tipped_cones_share_is_refused_within_a_few_splits`, `a_rim_offset_inside_the_zero_band_answers_alike_in_both_member_orders`.
- **Not run:** `topo`'s slow set (the release build ran out of memory), the rest of `sweep`'s slow set, body-level runs at `Interval`, and my probes at any tolerance other than 1e-9.

## Spec deviations

- Reported, and an improvement: the station window read from above rather than below; the nappes read apart.
- Reported, not an improvement as it stands: in-band mirror escalation (F1). It has no scheduled follow-up.
- Silent: the near-coaxial drop (F2).

## Rubric

- **Idiom/structure: 4.** One `separation_swing` now serves both readers, and the region replaces a lever pair.
- **Test quality: 4.** Scales, both scalars and both orders are covered, and the rows say what turns them red. One end of the swing is unpinned, and the disclosed in-band mirror case has no row.
- **Doc/comment honesty: 3.** The PR body is candid, but F3 is flatly wrong and F2's and F5's sentences claim more than holds.

**Probes** (in `/root/.local/share/cad-work/sect-r-apex/scratch/`):
- `r_apex_keep.rs`, worth keeping: three `geom-brep` rows. All are green on main; two are red at head (F1, F2), and the third is F4's.
- `r_apex_probe.rs`: the 400,000-pose differential.
- `r_apex_bodies.rs`: the body runs, as a `sweep` example.

The clone is back at the frozen head and clean. Nothing was posted or pushed.

## Style

Questions exercised: Q1 to Q8. The three that matter most are marked ★.

- ★ **Q1/Q7, two admission rules in a row.** `intersect.rs:4252` and `cones.rs:929`. `coc_station_reach` decides whether the region reaches a circle and escalates in band. Then `cone_ruled` asks `placement` nearly the same question of the circle's ball and reads in-band as across. Both are needed, but they disagree on what in-band means. **sure**
- ★ **Q4, the old premise survives in prose.** Besides F3, `docs/predicate-dimension-audit.md:432` still says `coc_coaxial` is the distance "plus sin×extent, and less it for the floor", then appends that the swing is over the window. The two halves contradict. `work/boxfinish/an-offset-read-twice-…:61` names `intersect::separation_range`, which is gone. The class is text citing the removed function or the apex reach; `work/` and route notes are where I would look for more. **sure**
- ★ **Q2, a caller's obligation held by prose.** `coaxial_wall`'s doc argues why a dropped circle is a sound "none here", and F2 is the gap in that argument. The justification is longer than the match arm it defends. **sure**
- **Q7, an impossible state is representable.** `CoaxialCircles { c1: Option, c2: Option }` permits both `None`; the doc promises "at least one does", and a separate error covers the other case. The one production caller flattens the pair and maps that error back to an empty list, so the split is made only to be undone. **likely**
- **Q1, `foot_lever` returns a pair whose first half nobody reads.** `extent.rs:2362`: after this PR both uses are `.1`, inside `lever_between`. **sure**
- **Q5, `BeyondOperandExtent` has drifted from its text.** The variant's doc now speaks of a region. Its message (`intersect.rs`, about 943) still says "outside the extent the section was sized for" and tells the reader to size the section to an extent. **likely**
- **Q3, the "both orders" rows cannot catch an order dependence.** The one-order mutant leaves them green (claim 6). They are not wrong, but the PR body cites them as evidence of order independence. **sure**
- **Q8, `cone_cylinder_section`'s doc keeps growing.** Its step 4 explains why the station and not the angle, why `Zero` keeps, and a measured 101 ε example, for one `min` and one `match`. The example is a measurement with no register. **likely**
- **Q7, the window is an unnamed `(T, T)`.** It passes through `range_along`, `separation_swing` and the station closure; the ordering `lo ≤ hi` and "read from which pivot" are conventions. F5 is that kind of slip. **unsure**
- **Q6.** The hone item stays open for the remaining over-reach, which is the right home. The in-band choice has none. **sure**
