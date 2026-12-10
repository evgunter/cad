# Review: PR 8806 `embedcone/cone-two-arc-run` at frozen head `0398e89a55`

<!-- R1 report, delivered verbatim by the reviewer (orchestrator transcription). Harness: 321,875 subagent tokens, 97 tool uses, 3,528,126 ms wall. -->

## Verdict: APPROVE-WITH-FIXES

No false certificate found. Every falsification attempt that executed came back clean. The fixes are missing pins and stale text, not soundness defects.

The PR gate is green on the head SHA itself: CI run 48466991237 (`pull_request`, head `0398e89a55`). I checked its log: the three new unit rows, the split-cone row, the flap row and the re-pinned base-cut row all ran and passed, as did three older crossing rows on cut cones' walls (`a_ball_through_a_cut_cones_wall_at_its_rim_corner_never_reads_embedded`, `a_ball_at_the_base_cuts_rim_corner_is_never_read_embedded`, `a_base_tipped_through_a_cut_cones_wall_never_reads_embedded`).

**Probe branches** (all off the frozen head, hosted `probe.yml`):
- `embedcone/cone-two-arc-run-rv-c7a41e-probe`: runs 48473897352, 48475812870, 48477122635. These are red by design: each probe row ends in a panic that carries its counts.
- `embedcone/cone-two-arc-run-rv-c7a41e-mutant-noconic`: run 48474356820.
- `embedcone/cone-two-arc-run-rv-c7a41e-mutant-noturn`: run 48474568278.

## Findings

**MINOR 1. The conic-carrier ask of `ruled_run` on a cone is guarded by no unit row.** DEMONSTRATED, sure.
- `crates/topo/src/injective.rs`, `ruled_run`.
- Mutant: a cone is admitted on `under_a_turn(o)` alone, with no `conic_arc`. All 406 rows of `injective::focal_rows` and `injective::presentation_rows` pass (run 48474356820, green).
- The conic carrier is what carries "u monotone, one turn per period". The cylinder has its negative pin (the `harmonic_rim` row in `presentation_rows`, `Structural` on a non-conic carrier); the cone has no twin.
- I ran only those two unit modules under this mutant, not the body suites. The mutant only loosens, so a body row could go red only by asserting a refusal on a cone with non-conic section edges; I know of none.

**MINOR 2. No committed row pins which side of a focal arc the face is presented on, or its rectangle.** BY-INSPECTION for the gap, measured for today's correctness; sure.
- `a_focal_image_is_presented_as_a_curve_on_a_cone_alone` asserts `Read::Of(Zeroed::Curve(_), true)` (injective.rs:50929). The side is a wildcard, though the doc says "the face on its far side from the ruling's".
- `seam_read` (injective.rs:51075) returns `run` and `past` only.
- The partner row pins the two sides relative to each other, so a flip of both presentations passes it.
- The cone-form row itself lists "the arc's graph with its side and rectangle" among the unit rows landing needs; it was not ported.
- My oracle shows the side is right today (below), so this is a pin gap, not a defect.

**MINOR 3. "Tour walk: not run… The nightly takes it" is unsupported.** Sure that no workflow names it.
- `demos/tour/examples/embed_walk.rs` appears in nothing under `.github/workflows/` or `scripts/`. The nightly runs the `demos/tour` nextest suite, which does not run examples.
- `work/embedcone/program.md` names the tour walk as the program's measure. It was skipped with no schedule.

**NOTE 4. The census after-measure covers six tests only.** Likely; not reached by me (two full slow census runs).
- `Form::of` now gives every cone focal arc a form, not only at the two-arc vertex. The cone-form row's own earlier count was 858,230 firings on closed sections.
- The re-measure's slice was 227 tests and 12,738 asks. Census-door asks on intermediate solids are asserted by no row, so a verdict moved in the other 221 tests, either way, is invisible to the gate.

**NOTE 5. The crossing body does not reach the arm.** Sure.
- The PR says so, and its own mutant table shows the flap stays `Violated` with either change reverted.
- The program's rule is met in the letter (a crossing body beside, not refused short of the crossing). No body-level pin goes red if the run falsely certifies; the unit partner row is the only negative at the arm.

**NOTE 6. A read arc wound over a turn gets a reading but no presentation.** DEMONSTRATED (run 48473897352), unsure it matters.
- With the read arc over a turn and the other under one, `reading_in` returns a reading, `present_chart` is `Local`, and the pair is `Split`. So an unreadable corner is typed "a smaller cell may".
- Not certified; an invalid input; inherited from the cylinder.

**NOTE 7. The PR's mutant runs predate the head.** Sure.
- Runs 48290791773 and 48291088973 are on SHAs `59abc7d189` and `21e331db66`, before the merge of main at `54650eccce`.
- I confirmed the second one's red list in its log (the split-cone row, the seam-run row, the partner row). I did not re-run the form mutant on the head.

## Claims

1. **Cone premise of `ruled_run`: survived.**
   - `Curve3` has only `Line`, `Circle` and `Ellipse`, so no hyperbola or parabola carrier can pass `conic_arc`.
   - The focal azimuth is cut-free and strictly monotone for |β| < 1, which `ChartCurve::of` certifies.
   - An other arc over a turn is refused: the noturn mutant reds `two_shared_arcs_of_a_cones_section_are_one_run_through_the_seam` (run 48474568278).
   - Presentation oracle against the section plane's own value (no row read), over 3 tilts, 7 seam points (not only the near vertex the PR's fixture uses), 3 spans, both orientations, both seam copies and 8 cells: 2012 of 2016 presented as the run, the rest `Local`. No face point outside `R`; side agrees at 82,236 curve samples, disagrees at 0.
   - Not attacked: an image inconsistent with its carrier (the inherited N1). A section near the apex was reasoned about (scale invariance) but not probed.
2. **`Form::Row` on a focal row adds no concession: survived.**
   - By reading: `Curved::psi` is `None` for a row; `sign_on` reads a run only under the graph separator; `deck` is `None` for a focal row, so no join is continued; the three `is_enclosed_only` gates exclude focal.
   - Arc alone in a cell: 202 presented, 206 `Local`, 0 wrong, side agree 8092 / disagree 0. 3096 same-side partner pairs: 0 certified.
   - Ruling's corner read by its shared arc: 54 of 54 `Curve(YLo)`, agree 2214 / disagree 0 (run 48475812870).
3. **Cells reaching the apex: survived.**
   - The run does present cells down to and through `v = 0` (cells to v = 0, −0.2 and −1.0: 24 of 24 each). Side agree 7134 / disagree 0, 0 face points outside `R`, 0 of 3456 same-side pairs certified. Whole-turn cells are `Local` (run 48477122635).
   - By reading: the region argument is made in the chart, and the sign is read along rulings (`S_v`), which does not degenerate at the apex.
4. **No body can reach `ruled_run` and cross: survived by argument; no such body built.**
   - On a manifold body the only face sharing both arcs with the wall is the cap. A plane meets the cone in the ellipse alone, so it cannot cross there.
   - A non-planar partner through both arcs (two quadrics sharing an ellipse) would be signed only by the graph separator's first-order rates over the whole rectangle. I did not find a verb that builds one: not reached.
   - Unit falsifier at the arm: 16,128 same-side pairs, 0 certified; 15,120 other-side pairs certified, so it is live (run 48473897352).
5. **Census movement holds no false `Embedded`: survived on the named bodies; the rest not reached.**
   - Independent oracle: the frustum cut by the half space, integrated from the sizes alone, against the mass door, for both halves of `CAP_CUT`, `CAP_CUT_HALF_TURN` and `BASE_CUT_WRAPPED`. Volume agrees to 3e-14..7e-13 relative, boundary area to 4e-11..9e-10.
   - So these bodies are the convex halves, each boundary covered once. Poses are rigid or mirror maps of them.
   - The other three tests' bodies, and all intermediate solids, were not checked.
6. **Mutants meaningful: partly.** Over-a-turn is pinned (noturn mutant red). The form-off and cylinder-only reds are as the PR says. The conic ask on a cone is not pinned (MINOR 1), and neither is the absolute side (MINOR 2). A wrong seam copy would fail `on_vertex` and red the seam-run row: by inspection, likely.
7. **Cylinder unchanged: survived, by inspection; sure.** `ruled_run`'s cylinder arm has the same conjuncts as before, and `Form::of` changed only for a focal row on a cone, which a cylinder never stores. The cylinder rows are green on the gate.
8. **Re-pin sound: survived.** Both halves of `BASE_CUT_WRAPPED` match the integral (volume 3e-14, area 4e-11 and 6e-11).

## Style

Exercised: Q1 (prose sweep and same-name fixtures), Q2, Q3, Q4 (grep for citers of the old premise and old names), Q5, Q6, Q7. Q8 only in part: `injective.rs` is about 51,000 lines and I did not read it end to end. I read the touched regions, the corner, run and sign path (`reading_in`, `graph_read`, `curve_onward`, `sign_on`, `graphs_of`, `ChartCurve`), and the `focal_rows` fixtures.

- **Q1, sure.** `focal_rows` mints a second `seam_section`, `about_the_seam` and `both_arcs` beside `presentation_rows`' (injective.rs:50954, 51043, 51063 against 44665, 44727, 29283). `both_arcs` is verbatim; `about_the_seam` differs by a cell argument. The PR body says the code is "one reading with a wider scope, not a second near-copy"; the rows are the copy. Class: any future surface joining `ruled_run` adds a third set.
- **Q1/Q5, sure.** `is_enclosed_only`'s doc (injective.rs:8639-8642) says it names "the rows read by their enclosures alone (`Form::Row`)". After this PR, `Form::Row` also holds a focal row on a cone, which the predicate excludes. Three gates use the predicate as a stand-in for "row-read" (10224, 10273, 11809). The scope is intended, but the two spellings of one set have parted.
- **Q4, sure.** `Pieces`' doc still says "A focal image is presented as a curve by no reading" (injective.rs:13340). The doc rotted; the code is right.
- **Q4, likely.** `chart_regular`'s doc opens "the rectangles the curved readings are argued on: off the apex" (injective.rs:8087-8088) and says a frustum wall's window is widened to the apex (8111). The curved reading does not ask it; the line corner is its one caller (11369). Probe 3 shows the curved reading does read apex cells. I think the doc overclaims rather than the code missing a guard, but that sentence is the only record of the intent.
- **Q4, sure.** Two open rows name `cylinder_run` as the live symbol: `work/embedchart/a-cylinders-shared-arc-running-on-along-an-unshared-arc-at-a-straight-angle-is-read-by-no-run.md:17` and `work/embedchart/a-spheres-corner-of-two-shared-circle-arcs-one-conic-cannot-confirm-is-read-by-no-run.md:19`. So does `work/embedcone/plan.md:12`.
- **Q5, likely.** `Form::Row`'s variant doc (injective.rs:7486-7490) lists projected, spiric-cap and focal rows and omits general and fitted, which `Form::of`'s doc includes. The comment at 14287 lists "projected, spline or spiric" and omits focal. These are hand-kept lists of one set.
- **Q3, sure.** The wildcard side: MINOR 2.
- **Q3, unsure.** The base-cut row reads its `Interval` leg under `if let Some(twin) = twin(..)`. At default ε that is always `Some`; below 1e-11 an unbuilt twin drops the leg silently, while the doc says "every pose is `Embedded` at both scalars". Older than this PR, but the re-pin kept the shape.
- **Q2, unsure.** `ruled_run`'s doc is about 15 lines over a 4-line conjunction. Its last sentence rests the reading on an invariant nothing here checks ("a body at rest holds the two within ε").
- **Q6, sure.** The tour walk: MINOR 3.
- **Q6, sure.** The PR body discloses the stale path `work/embed/a-torus-or-cone-corner-…` in the comment at injective.rs:11807 and leaves it; the file is under `work/embedchart/`.
- **Q6/Q7, likely.** The flap negative runs in 0.6 s on the gate yet is entered in the slow set (`.config/nextest.toml:1293`). A later PR that edits `injective.rs` but not the suite file will not run it, or the split-cone row, per PR.
- **Q7, unsure.** `chart.is_focal() && matches!(surface, Cone)` puts a surface condition inside a membership the other rows decide by kind alone. I would have given the focal row one named predicate beside `is_enclosed_only`.

## Disclosures

- The session scratchpad is shared with other agents. Another agent overwrote my scratch file `inj.rs` mid-review, and I read parts of it before noticing. It was source text of an `injective.rs` variant (the focal form present, the old name `cylinder_run`): no findings, no report. Every citation above was re-checked against the frozen head in a private directory.
- A directory listing there showed other agents' file names (`twocone.py`, `unit_probe.rs`, `patch_live.py` and others). I opened none.
- A process listing showed a sibling creating a worktree at `/home/evan/rv-c0ne-7b3e1f`. I did not enter it.
- I fetched and read no other `rv-*` or `analysis/*` branch and no PR comment.
- Two of my foreground polls were moved to the background by the harness after the time limit; none was armed deliberately.
- My worktree is removed. The three probe branches remain on the remote as evidence.
