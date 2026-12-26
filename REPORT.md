# Review of PR 11414 at a878e0fb9cd, against d21b451ab18

**Verdict: APPROVE-WITH-FIXES.** I found no wrong Proven, Refuted, Held or Short. Three things need fixing first: an undercut's `reach` can be false by orders of magnitude, a drafted round boss with a rim that is not level is not decided at its own angle, and `least_draft` takes seconds on an ordinary plate with holes.

## The claims

| # | Claim | Result |
|---|---|---|
| 1 | Proven is never wrong | **Held** in every body tried; the written argument has a gap for a torus (MINOR 1) |
| 2 | The side-and-nappe guard matters and works | **Held.** Three fixtures; without the guard two were seen falsely Proven |
| 3 | Refuted is never wrong, the reach is a true floor | The verdict **held**. The reach is **broken** in a body of several solids (MAJOR 1). `clear`'s let-off held, by inspection |
| 4 | Reversal, motion, order | Reversal **held**. Motion **broken** in a mild form: Refuted can become NotDecided (MINOR 3). Order: by inspection only |
| 5 | `least_draft`: held, short and its bounds are never wrong; own angle always held | Never wrong: **held**. "Own angle always held": **broken** for a cone with a rim that is not level (MAJOR 2) |
| 6 | lean.rs moves no existing answer | **Held** as far as run |
| 7 | Reasons are true, nothing reads as a pass | No refusal seen as a pass. Two reasons can be untrue (MINOR 4), and one unreachable arm fails open (MINOR 2) |
| 8 | Fast enough for every edit | `releases_along` **held**; `least_draft` **broken** (MAJOR 3) |
| 9 | The tests can fail | **Partly.** 13 of my 25 mutants survive the PR's rows, besides the guard's (MINOR 5) |
| 10 | Shape for later units | Mostly good; see Style |

**1.** I derived steps 1 to 4. A steepest line's shadow is square to the levels and its length is the run. Paths that spread outward give at most 2πρ·wᵢ of a disc, the sums add over faces, so ρ ≤ 2w. Holes only take away, several solids only add entries, and mixed planes and convex surfaces are covered. The torus is not covered as written. Evidence: random booleans of bricks, balls, rods, cones and rings (up to three parts, some moved up to about 500 m off), each Proven answer held to 1,681 lines through the material as a formula.

**2.** `two_sides_of_one_cylinder` (a half rod under a block grooved by the same rod) and `two_sides_by_one_turning` (two nappes; two sides of a ball). The kernel's operations gave the two faces separate records each time, so the fixtures put them on one with `Rechart::shared`; the result finishes. With the guard dropped the cylinder and the nappes answer Proven, and both are doubled. The ball was not reached under the mutant, since the row stops at the nappes.

**3, 4.** The same draws held each witness at its ends and on 108 lines within its reach. My first oracle flagged some (88 readings on seed 22, all of one kind: no material found past an end). The fault was its fixed step in thin material: the same draws read by geometric steps give none.

**5.** 60 cone walls at drawn pulls, with steepest lines traced numerically: no wrong answer at three tolerances. A drafted boss with a round foot and rim, turned and drawn, at 0.5 to 10 degrees and three sizes, posed two ways: every wall, torus and round held at its own angle.

**6.** Old and new `face_lean` side by side on drawn bodies: no change of class, and the largest relative difference printed was 2.3e-16. The run was stopped by its time limit before its summary, so I have no count. By inspection the new `max` with the farthest distance changes only negative sines, which the old caller cut to zero.

## Findings

### MAJOR 1. `Undercut::reach` is false where another solid stands beside the line. DEMONSTRATED
`crates/topo/src/release.rs:157`, `undercut_at`, `clear`. The field promises "a distance within which every other line along the pull leaves and enters again too". It is worked out from the two end faces alone, while the air between is read on the one line. In `a_reach_past_another_solid` a groove is filled by other solids but for a slit 15 nm to either side of the line at ε = 1e-9. The answer is Refuted with a reach of 0.0112 m, and a line 100 nm aside meets solid material throughout. It is the same at the other two tolerances. The verdict is right there. The module doc's argument for the reach has the same hole.

### MAJOR 2. A drafted round boss is not held at its own angle unless its rims are level. DEMONSTRATED
`crates/topo/src/lean.rs`, `greatest_on_edges` (the far quotient), read by `least_draft`. DR6 says the draft's angle can serve as the asked one. `a_cut_boss_asked_its_own_draft` cuts a cone by a slanted plane or bores it across, and asks along its axis. At 3 degrees, r = 0.5 m: NotDecided at its own angle (0 to 2.5e-5 m slanted, 6.9e-5 bored) and at 0.999 of it. At 10 degrees the bored one is still undecided at 0.99. A level boss holds. Every point leans by exactly the asked angle. Over each eighth of an edge the greatest numerator is divided by the farthest distance from the axis, which loosens by the spread of heights. The tracker's Owed bullet names cylinders and tori by a hair, and not this.

### MAJOR 3. `least_draft` is too slow for a check after every edit. DEMONSTRATED
Release build, debug assertions on (the repo's profile), another build sometimes running, so read these as rough.

| Part | Faces | `releases_along` | `least_draft`, whole body |
|---|---|---|---|
| star or n-gon prism | 102 | 1 to 2 ms | 5 to 25 ms |
| | 1,002 | 10 to 19 ms | 56 to 247 ms |
| n-gon prism | 5,002 | 57 to 154 ms | 0.3 to 1.3 s |
| plate with round holes | 206 | 7 to 44 ms | 0.5 to 2.4 s |
| | 1,928 | 0.2 to 1.0 s | 4.5 to 26 s |
| | 9,806 | 0.4 to 2.4 s | 27 to 188 s |

The 1,928-face plate builds in 3.7 s. It is about 10 ms a hole wall across the pull. `of_face` reads every sought point both ways and up to six more beside each, with a point-in-face each time, and never stops early (`least_draft.rs`, the loop over `sought`); `Below::run` in `lean.rs` does stop.

### MINOR
1. **Step 3 does not hold of a torus "as it stands"** (release.rs module doc). By inspection. One radial path crosses the inner and the outer quadrant, which are two steepest lines, so a face with a sliver below each equator shadows up to 2wᵢ of that path and the argument gives 4w. I found no body where it matters, since the discs that such rings cover are smaller.
2. **`least_draft.rs:189` fails open.** By inspection. If a face was read Short and `decide` then did not answer Positive, `(None, None)` returns Held. The two tests agree today, so I could not reach it.
3. **Moving a body can lose a refutation.** DEMONSTRATED. Of the draws that were moved, one in my first seed at ε = 1e-9 and one at 1e-6 went from Refuted to NotDecided. It never went to Proven. Both reaches were small beside the part (1.7e-5 m in the first). The search's starts turn on rounding.
4. **Two reasons can be untrue.** By inspection. `release.rs:349` and `:360` answer NotConvex, "this face leans that way", for a face whose lean is unsettled, or is within ε. `Several` says "different surfaces" for two sides of one surface, as claim 2's fixtures show.
5. **The rows leave dangerous arms untested, and the PR body says two mutants survive.** DEMONSTRATED. Survivors: dropping the curvature term of `aside` (my draws catch it, 11 failed readings); a ring off its axis read as coaxial; the uncounted check; the same-surface condition in `near`; an undecided crossing taken as off the face; the doubled bend on a cone; the landing check; the sign at the entry; the cosine in the lower bound; the far quotient; the slant in `steepest_arms`; the two turn-back terms of `longest` (my traces catch it, 8 wrong); `least` reported as the sine read. Some may be equivalent.
6. **DRAFT-DESIGN's Not-yet table lacks two gaps.** DR6 ends "whatever the kinds of their faces", but spline and spindle faces are not read. CLAUDE.md asks for the gap beside the rule. The undecided least drafts are missing too.

### NOTE
1. Nothing in soundness needs the nappe. A line crosses a double cone twice at most, once in and once out, so the side alone tells them apart. Reading it costs answers: an hourglass on one record, pulled across, reads as several. By inspection.
2. A wall that overhangs by 0.7ε is not decided, where DR6 says it releases. The PR pins this in a row and the page does not say it.
3. Shortfall is per face, so one wall cut in two can turn from not decided to held, while a release adds its faces up.

## Scores
- Structure: 4. Both answers sit on `lean.rs`'s bounds, and a witness is checked wherever it was found.
- Test quality: 3. The independent material oracle is good, but the arms in MINOR 5 can be broken unseen.
- Honesty of docs: 3. The limits are mostly stated, but the reach's promise is false and "two survive" does not match what I ran.

## Style
Questions exercised: Q1 to Q7. Q8 in part: I read the three modules and their tests in full, and little of their neighbours.

- **Matters most (Q1, sure).** `least_draft.rs:95` `WithinEnds { below, above }` is `lean.rs`'s `LeanRun { below, above }` again, both public, for a number bounded from both sides. Other bracket types are likely in `clearance.rs` and `spiric_arc.rs`.
- **Matters most (Q1, likely).** `along`, `roots` and `misses` in release.rs write the line-quadric equation and its roots afresh, beside `geom_brep::curve_face::line_quadric`, whose torus arm the same function calls. The general door there is test-only today, so this may be a home to make.
- **Matters most (Q7, likely).** The two doors differ where a caller holds both: `releases_along` takes a finished body, a band and a tol, and `least_draft` a raw body and a band. A sense is meaningless before a finish, though a least draft does not read one.
- (Q5, sure) `Undercut::reach` promises more than it does: MAJOR 1.
- (Q3, sure) The PR's ring row accepts a lower bound of 0.01 of the truth, so it would not notice that bound getting much worse.
- (Q2, likely) release.rs's proof is long prose that no code states, and the torus sentence is where it slipped.
- (Q4, sure) `greatest` changed its contract to return negative sines. The caller that remains cuts them off, and nothing tests the new half.
- (Q6, sure) The outline-of-the-shadows work is filed as a unit. The slanted-rim gap and the times are not filed.
- (Q7, unsure) `line_near` returns a triple with an inner Option and needs a `type_complexity` allow. A small type would say what is found.
- (Q7, unsure) `Unproven` and `DraftUndecided` have no Display, though `AskedDraft` and `LeanUnread` do. The next unit will have to word them.
- (Q7, unsure) `Unsettled` wins over `Several`, so a body that is undecided for two sure faces can be told that a third is loose. Settling that one would not help.
- For the next unit: `proven` takes one way at a time and `undercut_at` takes any pair, so a second proving argument and a wider search both fit in without reshaping.

## What I ran
- The PR's 14 rows, debug build, at ε = 1e-9, 1e-6 and 1.37e-12: all pass.
- Drawn booleans, final oracle: seeds 1 and 2 at 1e-9 and 1e-6, 70 bodies and three pulls each, and seed 22 at 1e-9, 60 bodies: no wrong answer. Seed 11 at 1e-9, 60 bodies, on the earlier oracle: none either.
- The slit, two-sides, boss and traced probes at all three tolerances. The cut boss at 1e-9 and 1e-6; at 1.37e-12 it hit its time limit.
- Mutants, each against the PR's rows at 1e-9. Of the survivors, only four were also run to the end on my drawn booleans: the curvature term (caught), and the cone's doubled bend, the landing check and the sign at the entry (all survive).

**Not run or not finished:** drawn booleans at 1.37e-12; my probes on intervals; the `moved_bodies` probe, which printed nothing before I stopped waiting; face and solid order; the rest of the workspace's tests, the lint gates and CI.

**Files:** probes in `crates/sweep/tests/review_release_probes.rs`, with a `[[test]]` entry. `review-mutants/` holds the mutant patch, the merge base's lean.rs and the comparison that needs both.
