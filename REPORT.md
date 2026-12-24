# Review of PR 10829 at ba985d69ca

**Verdict: APPROVE-WITH-FIXES.** The code is right wherever I could test it, and no body that main shelled is lost. The fixes are to text and to the tracker. The PR says that no part needs the touches `pose` cannot name, and one does: a drafted cup with a rounded floor and one sharp corner.

How "main" was run: a switch on the probe branch turns the new question off, which gives main's code path (mode 1). Mode 0 is the PR.

## Findings

### MAJOR
None.

### MINOR

**1. A part that needs a touch `pose` does not name exists, and it is a drafted cup.** `touches_about` in `offset_derive.rs`; PR body, "What this does not reach". DEMONSTRATED, sure.
- Body: the author's cup, with three of its four wall corners rounded, the fourth sharp, and the floor edges between rounded corners rounded, all at one radius.
- At the default ε:

| length | shells that refuse with this symptom, of 84 (seven sets of drafts) |
|---|---|
| 60 m | 15 |
| 20 m (run as 2 m at ε = 1e-10) | 5 |
| 6 m (run as 2 m at ε = 3.3e-10), 2 m, 60 mm | 0 |

- At ε = 1.37e-12: 17 of 84 at 60 mm, and 58 of 84 at 2 m.
- The symptom is the tracker row's own: "two edges move one corner of the face to points 1.571e-7 m apart" (drafts -5, -5, -9, -2 at 60 m). A few more, at drafts of 0.01 to 1 degrees, refuse on a wall clearance in the band. I do not count those against the PR.
- Cause: the trace at the 60 m corners shows `Ellipse x Cylinder`, read `Isolated(Ladder)`. The wall round meets the unrounded floor in an ellipse that lies in the floor's plane. The floor round beside it is tangent to that plane along a line, so the ellipse touches it. That is an exact touch, and the Newton's answer stands. The trace of three such refusals is what I ran; the tangency is by argument.
- What it falsifies: "No part that needs this is known" in the body, and "shells at any size" in the title for this cup. The tracker row's "Done when" ("read as touching it at every tolerance the kernel takes") is not met either, so the row should not close as it stands. The remainder needs a row of its own or this one rescoped.
- Main refuses these too. It is a gap, and no regression.

**2. The body names one kind of answer that changes. There are three.** `analytic_root`. DEMONSTRATED, sure. In 400,000 random carrier and wall pairs:
- a true crossing with a dip of at most ε became a graze (30,994; the stated one);
- an outer escalation became a graze (1,389);
- `NoRoot` became a graze (425).

The last two are better answers, and the code comment half says so ("on the surface to the last digit or not quite"). The body should say it, because `NoRoot` and an escalation both refuse the corner on main, and a graze does not.

**3. "Up to √(2·r·ε), 9 µm at 40 mm" is not a bound for a line that runs obliquely along a wall.** PR body and the tracker row. DEMONSTRATED, sure. The radius that counts is the dip's own along the line, `r / sin²` of its angle to the axis. The largest distance I saw from a root to the middle of its dip was 5.8 mm (line and cylinder) and 55 mm (line and cone), at wall sizes up to 30 m, where √(2rε) is 0.24 mm. For circles and ellipses against planes it was 1.4 mm. The depth never passed ε, so the rule is right and only the figure is wrong.

**4. The rounded-floor cup row checks validity and a closed mesh only.** `shells` in `shell_drafted_cup.rs` returns before any size is measured where `cup.floored`. BY-INSPECTION, sure. Those two checks alone have passed wrong bodies in this repo. The bodies are right today: in my runs every sampled cavity vertex stood `t` from a kept face. The row does not hold that.

### NOTE

**5. The list of what `pose` does not reach is too short.** It names an ellipse against a cylinder, a cone or a torus. In the fuzz no touch was named for: anything against a torus, lines included; a circle against a cone; an ellipse against a sphere. A circle against a cylinder gave 3 in 26,468. DEMONSTRATED, sure.

**6. An undecided pose does occur, with a sound answer.** The author logged none. The bitten boxes below gave 99, at dips between ε and Kε. DEMONSTRATED, sure.

**7. No row pins that a grazed surface must be covered by another edge.** With that refusal removed in `solve_corners`, all 280 topo offset, replace-face and shell rows and all 131 sweep shell rows I ran stayed green. The bitten boxes did not separate it either. The rule is older than this PR, which now leans on it more. DEMONSTRATED for those rows; I found no body where it matters (unsure that one exists).

**8. `topo::root_along` changes too, and the body does not say what that means for an import.** A touch now frees the vertex in step-import (`RootRead::Decided`), where main took the Newton's point. The body reports only that no import row moved. BY-INSPECTION, sure. My 90 bodies never reached a touch there (claim 6).

**9. `.config/nextest.toml`**: five rows join the slow set and the cost comment lists four. The rounded-floor row is the one missing. BY-INSPECTION, sure.

## The claims

| # | result | by what |
|---|---|---|
| 1 | **Held** | 400,000 pairs, five wall kinds, lines, circles and ellipses, walls of 4 mm to 30 m, dips from 1e-3 ε to 1e4 ε. Signed distances were written in the probe, not taken from the kernel. No crossing lost: the deepest dip turned into a touch was 0.9997 ε. Splines and marched sections not fuzzed; a spline carrier returns before the new code. |
| 2 | **Held for bodies, fell as worded** | Findings 2 and 3. No body that main shelled refused or came out invalid, in about 3,500 shells. See below. |
| 3 | **Held where tested** | All three edges touching: 12 bitten boxes at 12 dips. Every one within the band refuses, either as a graze with its true sine or as undecided corner agreement. None was placed. A corner with only two edges was not tested. |
| 4 | **Held** | Structural. `pose` answers `Tangent` only for a line or conic against a plane, a line against a cylinder, sphere or cone, and the first-harmonic conics. Each has at most two roots, and the touch is both. It never answers it for a torus, so "touches a torus and crosses it further on" cannot arise. The fuzz agrees: 0 cases with no second root beside the touch. |
| 5 | **Held** | A lane choice in the sense of DESIGN `[verdicts.consumers]`. The Newton's root is still held to the surface within ε and to the corner's other edges within ε. In the undecided cases the corner agreement did the refusing. |
| 6 | **Held** | `analytic_root` is reached from `solve_corners`, `line_crossing` and `root_along` only. By search, the axial door, `draft.rs` and the blends do not call it. Import: 90 bodies (cups, and boxes with a corner a hair off tangent), each at full digits and rounded to 9 and 7 decimals: identical to main in all 270, but no touch was met, so this is weak evidence. |
| 7 | **Held** | Table below. |
| 8 | **Held, but for finding 1** | Table below. |
| 9 | **Mostly held** | Table below. |

### Claim 2: which is it, refuse or move?

Neither, in any body I built.
- **A dip that lasts under an offset** needs the wall to be nearly tangent to one of the edge's own faces: the corner line of two faces moves `t` along a third normal only where that normal is one of theirs. I built 68 cases of that, a box with one arc corner off tangent by dips of 0 to 1e4 ε, floor level or leaning. The 544 shells gave 223 that both shell, 316 that both refuse, 5 that only the PR shells, and 0 that only main shells. With a leaning floor, main already refuses every nonzero dip under ε at the section of the two walls.
- **A dip that the offset happens to pass through** needs `t` within about 2.4 ε of one value. I built it: a box whose upright edge is bitten by a level cylinder, 12 boxes, 12 dips. 48 both shell, 96 both refuse, 0 differ in outcome. Main refuses at dips under about 10 ε as undecided, so there was nothing to lose. The PR's words are better at 0.01 to 0.5 ε: "grazes the edge" in place of a raw margin.

### Claim 7: time to shell open, release, 15 alternated runs

| part | here, mean (least), ms | main, mean (least), ms |
|---|---|---|
| plain box | 1.91 (1.81) | 1.86 (1.79) |
| rounded box | 45.5 (42.8) | 45.5 (42.7) |
| drafted cup, rounded floor | 59.2 (53.3) | 58.4 (49.1) |
| pipe tee | 1645 (1513) | 1591 (1361) |

The box's touch questions cost nothing that shows. The tee's 3% is inside its own spread on a machine that was also building.

### Claim 8: cups beyond the author's

Lengths 1 mm, 60 mm, 2 m and 60 m; seven sets of four unequal drafts, from -9 to 40 degrees and one of 0.01 to 1; walls at 0.02, 0.5 and 0.97 of the least radius; open, and closed at 0.5; three poses: as built, turned, turned and moved 10 m. Each result had to be valid, mesh closed, have a mesh volume that agrees with the measured one, and have each sampled cavity vertex `t` from a kept face. Sharp floors are also held to a closed form of mine for unequal drafts and radii.

| family | shells | main | here |
|---|---|---|---|
| sharp floor, equal and unequal corner radii | 672 | 286 | 663 |
| sharp floor, some corners left sharp | 1008 | 498 | 993 |
| rounded floor, all or some corners | 1008 | 514 | 945 |
| upright walls with toroidal corners, 1 mm to 60 m (run stopped early) | 153 | 153 | 153 |

- **None that main shells is lost, and no wrong body.** Three 1 mm cups at 0.01 degrees missed my volume limit by 8e-17 m³ on main and here alike, which is well under ε over their walls. I count it as my limit being too tight. They are in neither column.
- The refusals left in the first two rows are all 1 mm cups at drafts of 0.01 to 1 degrees, on main too, and none is about a touch.
- The author's rounded floors with all four corners rounded: only the 1 mm, 0.01 degree cup refuses (6 shells).
- A floor radius unlike the wall corners' could not be built on a drafted cup: the fillet has no blend for that pair.

### Claim 9: mutants

Run on topo's 280 offset, replace-face and shell rows, and 131 sweep shell rows.

| mutant | red |
|---|---|
| never a touch | both new `graze_reach` rows, both cup rows |
| always a touch | `a_dip_under_the_band...`, two `crossings` rows, four `shell_curved_mouth` rows; the new cup and prism rows stay green |
| over the edge's own span | `a_touch_past_the_edges_end...`, the sharp-floored cup |
| graze not required of another edge | none (finding 7) |
| a line over ten reaches | none in topo; harmless, as claim 4 says why |

These agree with the two mutants in the body. I ran at ε = 1e-9, so I did not check that the prisms go red at 1.37e-12.

## Deviations from the PR and its row

- Silent: findings 1, 2, 5 and 8.
- Reported: the dip rule, and that no row takes a whole body with such a dip through the offset.

## Rubric

- **Idiom and structure: 5.** One private function, one call site, no new constant, and it reuses the kernel's one reader of curve against face.
- **Test quality: 4.** The two unit rows pin both sides of the line and the stretch. The rounded-floor row measures nothing, and the covering rule is unpinned.
- **Doc and comment honesty: 3.** The code comments are accurate. The body's "no part is known" and its 9 µm do not hold.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. The two that matter most are marked.

- **(matters) Q6, `work/shell/a-newton-toward-a-touch-...md`.** The gap that the body discloses has no row of its own, and finding 1 shows that it is live. Sure.
- **(matters) Q3, `shell_drafted_cup.rs`, `shells`.** The early return makes one helper do two different jobs, and the test's name says only "shells". Sure.
- Q1, `shell_drafted_cup.rs` and `shell_part_rounded_prism.rs`. The two new files each write the same sequence: shell, validate, tessellate, `check_mesh`, measure, compare. Each also has its own search for the flat top and for a vertex's point. `shell_rounded_box.rs` has a `shells` and a `top` as well, so this is probably a class across the shell suites. Likely.
- Q2, `analytic_root`'s doc comment. It is now longer than most of the function's steps, and the new paragraph tells the story of the Newton's halving that `touches_about`'s own comment then partly repeats. Likely.
- Q7, `analytic_root`. The Newton always runs its 25 steps and the pose is asked afterwards. For the pairs where `pose` has a closed form, asking first would need no Newton at a touch. It may be that the stretch needs the Newton's end; I could not tell. Unsure.
- Q5, the `edge_crossings` and `solve_corners` signatures now take `ScalarLanes` where they took `Decide` and `StoresFoot`. Forced by the call, and nothing says so. Harmless. Unsure.
- Q4: I searched the offset sources for text that relied on the Newton's angle test being the only reader of a graze, and found none stale.

## What was run

- Executed: the probe `crates/sweep/examples/review_10829_probe.rs` (`roots`, `near`, `bite`, `cups`, `time`), `crates/step-import/examples/review_10829_import.rs`, and the mutants through `REVIEW_ENV_MODE`, all on `shell/review-10829`.
- Not reached: the full topo, sweep, step-import and editor-core suites; ε = 1e-6; the interval scalar and duals; spline and marched carriers; a corner of two edges; a body whose import meets a touch; outward offsets of a body on their own.
- Isolation: a directory named `shell-review-10256-r2` was visible in a listing of the shared work folder. I opened nothing in it, and no review branch or log.
- Start 22:03 UTC, end 23:55 UTC, 2026-12-24.
- Tokens: input missing, output missing, cache write missing, cache read missing.
