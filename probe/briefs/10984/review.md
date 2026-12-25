You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 10984, at the FROZEN HEAD `eb9142050ec1ae4168c7789f668753d904a671d1`, against its merge base with main, `a7ac763dbb91a0a5861634a0186964bef9d97d7c`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** Two edges that lie on one circle or one ellipse either share a stretch of it (a "run"), or meet at points only. Main showed a run by a witness, a point halfway between neighbouring ends. This PR reads the overlap's LENGTH, between a lower and an upper bound: past the band's escalation at every member of a parameter box there is a run, short of it at every member there is none, and between the two the pair is refused, with the reading on the record. A box of parameters is certified only where its record of decisions is the one that its nominal member leaves and no reading is left open.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/geom-brep/README.md`: C5 and its stretch rule, and what it says about two edges of one curve.
- `crates/geom-brep/src/curve_pair/arcs_run.rs`, whole; in `curve_pair.rs`: `closed`, `inside`, `Found::read_ends` and what follows on a short overlap, `Meetings`, `MeetRefusal`; in `curve_pair/pose.rs`: `Pose::Coincident`, `RunShown`, `Pose::Run`, `conics_in_one_plane`, `speeds_within`, `line_line`; in `curve_pair/span.rs`: `Span::witness_params`, `ended`.
- `crates/geom-core/src/k_stats.rs`: `ask`, `step`, `straddle`, `Answer`, `Answered`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/10984 --jq .body`, `gh api repos/evgunter/cad/issues/10984/comments`), and the rows under `work/` that it changes.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **A run is named only where there is one, and "none" only where there is none**, for two arcs of one circle or ellipse: any widths, up to and past half a turn and nearly the whole; whole turns, with ends (a seam) and without; arcs that share two runs; either sense, either order, either naming of the carrier (an ellipse by its other axis or turned by half a turn, a circle by any zero). Compare with the true overlap, computed by you.
2. **The same where the two carriers are one only within the band**: radii, centres, planes and an ellipse's axes off by a part of the zero, and a nearly round ellipse whose two namings have different axes. All lengths are then taken in the first's parameter: is the overlap still bounded on both sides?
3. **The joints.** Two ends that met are taken off by `sum − 2π`. Try ends that met only within the zero, an end that met both of the other's ends (a very short arc, or one that nearly closes), one joint with a second overlap at the far side, both joints with a gap or an overlap there within the band, and ends of the same sense and of opposite.
4. **The point named is inside both arcs at every member**, by the length that `inside` hands on as its margin without reading its place again. Boxes in which the second's middle can stand on either side of half a turn from the first's, wide boxes, and boxed radii.
5. **"None" loses no meeting**: where the length is short of the escalation, the ends' own meetings hold every point that the two share, and are neither none nor two. Overlaps from 0 to 3 escalations, of two ends, of one arc inside the other, at all three ε.
6. **Over a box the record is the nominal's, or something is left open**: for a run, for none, and for the refusal. The two bounds are read inside one question (`EdgePairPose::ArcsRun`): what of them stays on the log for each answer? Can a box answer by the lower bound and a member by the upper?
7. **The table of moved `f64` answers is complete in kind**: draw pairs on main and here and compare. Any pair that main answers and this refuses, or answers otherwise, beside the one in the body, is a finding. Say with which ε and sizes.
8. **No reader wants more than it gets**: one run is reported of two, `only_runs` (was `alone`), the point's place moved from a witness to the overlap's middle. Look for a reader that takes the reported run for the only one, or that needs the refusal's old name.
9. **The rows can go red** for what their docs say.

**Weigh in the style lane:** Q1 (`ArcsRun` and `EdgePairPose::Overlap` for arcs beside `Pose::Run` for lines, which decides the same length in the pose; `RunShown`; what still uses `witness_params`), Q2 (the module docs of `arcs_run.rs`: is every sentence needed and true), Q4 (who still says that arcs have witnesses), Q6.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading, `f64` draws through `curve_pair::meet` in both orders, on main and here, for claims 1 to 5 and 7, boxes with their members for 4 and 6, and the mutants that you find worth it. geom-brep's test build is slow: write one test module of your own and iterate with a name filter. Don't run whole suites: the author runs geom-brep, topo, sweep and editor-core on this head.
- Reds that main has too: say so by name, and go on. `a_fillets_touch_on_a_cone_is_proved_over_a_box_of_any_width` and `a_touch_that_is_no_identity_is_left_undecided_over_a_wide_box` are red on main at 1e-6 and 1.37e-12.
- Push rows and probes worth keeping to `review/arcs-run` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
