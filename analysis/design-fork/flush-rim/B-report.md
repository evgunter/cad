## For Ev

**Recommendation (likely).** Treat a rim that lies within ε of a plane face as what D2 already says it is: a curve known in advance, the wall's own boundary row. The boolean keeps that edge instead of re-finding it as an intersection.

- **On or off the face is decided by distance, never by side.** At most ε from the plane is on it; between ε and Kε escalates typed, as it does today; which side of the plane the rim stands on is never read.
- **It is certified per surface, with no limb 3 and no clear test.** On the wall it is the exact row. On the plane it is certified by its measured distance, by the wall's slope across the rim being one-signed with a margin, and by every exact solution beside the rim lying within ε of it.
- **The search (C3) keeps its exact answers.** It just stops being the source of a curve the kernel already holds.

Flush poses a few ulps off then build at their closed form on either side, and none of them reaches `JoinDesync`.

### Premise check

- **The clear rule is not your wording.** C3's "nothing where the strip is clear of the plane" and C2's "with no piece of it clear" were each written by an agent fix pass (commits `e66fd2f8cf`, 2026-10-03, and `850495a8f2`, 2026-10-04). You approved them with "sounds good!" and "this is good!". Your own words in #3862 were on other points: ε rather than Kε is the coincidence cut, and no fallback region ("certainly not (ii)"). #3862 was opened because "the answer forks on the sign of a sub-ε offset"; the clear arm kept that fork.
- **You have already ruled this situation for two spline walls.** PR 5933 ("nice catch, sounds good!", 2026-10-28) said: the exact intersection at a shared row "is the rim or nothing, decided by one rounding, so no witness certificate can ever prove it"; limb 3 belongs to a witness selector; a rim known in advance is certified per surface. PR 4012's side arm is older and is the text that conflicts with it. The structural form that was built (`SharedRow`) covers two spline or two analytic walls only. A spline row on a plane is the missing arm, and PR 9303 fills the gap with a witness edge and the side arm.
- **The two answers do not contradict; one is asked the wrong question.** The section's reading is the exact zero set (empty, which is true). The join's `EdgeOnPlane` is the band decision (on the face, also true). In `germ_branch` every germ along an edge rides that edge's own curve, except plane × spline wall, which rides "its foot's component" of the section. Its stated reason is that the edge "lies on both faces' surfaces, so on their section", and that holds only within the band.
- **Today's side arm never proved a zero exists.** It accepts any stretch whose sign it cannot certify. So an edge's validity turns on whether rounding lets a sign be proved: a rim 1e-16 above the plane is provably clear and refuses, a rim at 0 is not and certifies.

### Measured

Lofted cylinder (r = 1, h = 2) on the 4 × 4 brick, both unions, default ε (1e-9). "Sign-blind" is that commit with the clear test switched off at both doors, a throwaway probe.

| pose | as on that commit | sign-blind |
|---|---|---|
| brick top 1e-16 below the rim | `JoinDesync` on main (the filed item's own reading) | builds, closed, 11 faces |
| top 1e-13 below | `JoinDesync` | builds, closed |
| top 0.9ε below | `JoinDesync` | builds, closed |
| top 0.9ε above | builds | not run |
| brick turned 3e-13 rad about x | refuses `Count { solutions: 0 }` (the question's own reading) | builds, closed |

- Every sign-blind build has the volume error of the exact-flush build (+1.01e-7 and −1.17e-7 against 2π + 16, inside the measurement's 1e-5 pad).
- Of the boundary, one-arc, section and chart unit tests (41), only the four that pin the clear reading itself go red. The fold on a side and the cover-past-ε rows still refuse.
- One carry row that pins the refusal also goes red; that suite was cut off by my time limit, so its other rows are unverified.
- So the clear test protects one case only: faces within ε of each other that provably do not touch exactly. D4 calls that coincident.

### The answers, as final states

**A. The rim is structural (recommended).**
- **What it makes true.** One decision (distance, D4-banded) says the edge lies on the face. The edge keeps its curve. At rest the same per-surface reading certifies it, so build and rest cannot disagree.
- **What retires.** Limb 3's side-arm sentence in C2, `CarryRefusal::SideRow`, and the sentence PR 9303 adds to the README about refusing a row on the far side.
- **What is added.** C2's structural paragraph gains the form "a spline wall's row on an implicit partner" with its three readings.
- **What it leaves possible.** A rim within ε of the plane with a distinct exact curve 1–2ε inside it (a shallow crossing) carries both; they do not read apart, and it escalates typed. That is a real ambiguity.
- **Reversibility.** A to B is a contained move of where the certificate lives.

**B. Keep the witness edge and side arm; drop the clear clause within ε at both doors.**
- This is what I measured, so it builds the same poses today.
- Limb 3's claim on a side becomes "at most one arc, possibly none", which is no longer the one-arc theorem it states.
- Rows stay witness edges against PR 5933.
- The join and the boundary pass still each decide "is this rim within ε" on their own, so a disagreement near the ε cut stays possible and must be typed separately.

**C. Keep the rule; type the desync as the `EdgeOnPlane` escalation.**
- Nothing unsound.
- A flush pose off by one rounding on the far side never builds at any ε, since no ε from 1e-6 to 1e-12 resolves 1e-13.
- The user is told to move geometry they cannot see is off.
- It fails the P0's "ordinary operation" bar.

**Worked example.** Brick top at z = −1e-13, rim at z = 0, wall rising.
- Exact: no intersection.
- Today: the search says empty, the join says the rim is on the face, and the union dies as a broken invariant.
- Under A: the rim is 1e-13 from the plane, so it is on it. The rim row is the edge between the wall and the brick's top, certified by that distance. The union is 2π + 16.
- At z = −3e-9 it escalates on `EdgeOnPlane`, as now.

### Ratified text I would change

- **C2 (`crates/geom-brep/README.md`).** Retire "or a stretch of its boundary on a side … with no piece of it clear …" and the side's end clause. Extend the structural paragraph as in A.
- **C3.** Unchanged under A. Under B, "nothing where the strip is clear" applies only beyond ε.
- **The general class.** Any boundary curve of one face within ε of another face follows the same rule: kept, and certified by distance on the partner. Conic edges already ride their own curve. C3's corner arm ("nothing where the corner's distance has that sign too") is the same sign fork for a vertex within ε of a face; I did not measure it.
- **The open item `d4-placement-carrier-to-locus-within-eps`** asks the same question from the other side: is an edge within ε of the locus, or of both surfaces? A answers it for rows only.

### Confidence

- Recommendation A over B: `likely`.
- Sign-blindness within ε (A or B) over C: `sure`.
- The clear clauses are agent-written and were approved in passing: `sure`.
- PR 5933 covers this case in spirit: `likely`. Its text speaks of two walls' shared row, and a plane's image of a rim is not a row of the plane's chart.
- Sign-blind poses build closed at the closed form: `sure` for the six runs measured.

## For the orchestrator

- **Probe edits.** I applied uncommitted probe edits inside my own scratch worktree and nowhere else: an env-gated `return false` in `ssi::boundary::clears`, the earlier reviewers' `zz_review_offsets` and `zz_review_tilt` probes, and a slim `zz` test target. The worktree and target dir are deleted. The diff of tracked files is `/tmp/claude-0/s/865177834966/scratchpad/fork-flush/B/experiment.diff`, and the logs (`exp-*.log`, `def-off.log`) are beside it. `zz.rs` was untracked and is gone; it was a five-line root including `common/op_census.rs` and the census suite.
- **Build cost.** The sweep `all` test binary was OOM-killed twice by the shared cgroup (rustc at about 4.4 GB RSS), which is why I used the slim target. The box ran at load 13–16 throughout, so each union took 5–12 minutes of wall time.
- **Not measured.**
  - Sign-blind at top 1e-10 below, 1e-10 above and tilt 3e-10: killed unfinished.
  - The 1e-16 row's "as on that commit" cell is the filed item's reading on main, and the tilt row's is your brief's; I re-ran only top 1e-13 below, 0.9ε below and 0.9ε above without the switch.
  - Any ε other than the default.
  - PR 9319's 18 runs at off-flush poses.
  - The corner arm.
  - Design A itself: nothing of it is built. The sign-blind probe is design B, and stands in for A only at the level of which poses build.
- **Errors or imprecision in the brief.**
  - "The rule Ev set in PR 3862" is covered in the premise check above.
  - "Within the band" needs splitting. `BoundarySection::On` is read up to Kε (sup "not decided positive"); a `Side` region needs the cover within ε. A far-side rim between ε and Kε stays the exact empty answer under every option, and the join escalates before it matters, as the 3e-9 and 4e-9 rows show.
- **PR 9303.** Its added README sentence ("a row that stands anywhere within the band on the side of the partner the wall rises away from … is refused") writes the sign fork into a ratified page. If it merges before this fork is answered, the fork PR should name that sentence as superseded.
- **PR 9319.** It is an independent door. Its W1′ argument (a `Side` region lies inside the band of the other face's plane, so no point is in both interiors) is a band argument that holds on either sign. On the clear side there is no region and nothing to clear, so I expect its runs to share 9303's asymmetry only where they reach the join. That is unverified.
- **Off the question, not filed.**
  - `an_offset_inside_the_band_answers_by_its_distance_never_by_its_sign` (`crates/geom-brep/tests/m5_pr7_ssi.rs`) asserts a region at ½ε inside and the empty answer at ½ε outside. Its title and doc ("No answer inside the band forks on its sign") say the opposite of what it pins.
  - The earlier reviewers' log (`rev9303/cyl2.log`) shows a lofted cylinder stacked on another's cap refusing all six ops with `SplineCrossingUnsettled { why: Floor }`. I did not check whether that is filed.
- **Sources.** Ev's own comments are in `c3862.txt` and `c4012.txt` in my scratch dir (the lowercase one-liners; the long ones are agent posts under the same account). PR 5933's body and Ev's one comment were read through `gh api`.