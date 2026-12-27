You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE unit, PR 11827, at the FROZEN HEAD ad7432dd78665191b2b3d5ab7c09b70e9443bc3c. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** `curve_pair::pose` says how two spans of lines stand: apart, crossing, one line, or sharing a *run* (their overlap is past the band, and at both its ends the two are within the zero of each other). Over a box (an `Interval` or `Sym<Interval>` scalar) an answer must be every member's; where members differ the pose refuses with the reading that was left open, and the drive splits the box, unless that reading is a *terminal sliver*, which refuses for good. On main the pose could answer "crossing" past an open offset, and it read the overlap along the first line only. The PR reads a run along either line, puts one check (`Laid::run_left_open`) before every pose that says "no run" to a caller, and lets that check speak ahead of any other refusal. Readers in `topo` drop the log of a pair that decides (ledger row F54), so a false "no run" is heard by nobody: that is the risk. The other risk is a box that main settled and that now splits, or refuses.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11827`, `.../issues/11827/comments`).
- `crates/geom-brep/src/curve_pair/pose.rs`: the module docs on two lines, `beside`, `Laid`, `line_line`, `route`, `stands`, `past_less`; `curve_pair/runs_along.rs`; `OpenRuns` and `step` in `crates/geom-core/src/k_stats.rs`; `docs/DESIGN.md` `[verdicts]`, `[verdicts.bound]`, `[verdicts.apart]`; `crates/geom-core/ERROR-DESIGN.md` E6 and E12.
- The tracker rows that the diff closes, changes and opens.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **No box says "no run" where a member runs**, over `Interval` and `Sym<Interval>`, at 1e-9, 1e-6 and 1.37e-12, whichever span is first. The author's draws overlap by 8 to 12 ε or by far more, in a plane, with ends that move by up to a zero. Draw what they do not have: ends that move by millimetres; one parameter that moves BOTH spans; directions that move with the box; overlaps of 1 to 3 ε beside long spans; two lines in space whose gap is out of the plane of their tilt; spans joined at a stored vertex.
2. **`tilted`, "the tilt keeps every member from a run"**: the farther end stands off by at least half of what the lines part over the overlap, and a run's overlap is longer than the escalation's width. Check the argument on paper with its rounding, then at its edge, `K` near 2 too: is there a pair that `beside` calls a run and `tilted` says cannot be one?
3. **`short` by a distance between ends**: every pair of ends in its list bounds the overlap, for spans that run one way, opposite ways, and where `Sense` is undecided. Its refusals leave the log (`step(…, |_| true)`): may a member decide otherwise there with nothing open?
4. **The order chooses no answer.** `beside` keeps the second line's reading only where the first is `None` or the second runs. Take a pair for which one line says `Crossing` or `Apart` and the other is open: the two orders then take different roads. Do they give the same pose, the same refusal, the same record? Say how often they part, at `f64` and over a box, and whether a caller can tell.
5. **Box and member leave one record.** Compare WHOLE records (names, signs, roles), box against members, and not the answer alone, for boxes that close: a run found along the second line at the box and along the first at a member; `no_run` reached by the tilt at one and by a distance at the other; `one_curve` over an open offset.
6. **"A run left open is what the pair is refused by"**, ahead of the router's own refusal, which is dropped from the log. Is there a pair where the dropped one is what a smaller box could settle and the kept one is a terminal sliver, so that a box is now refused for good that main split? The row `a_run_left_open_leaves_no_final_reading_beside_it` leaves out `Sense`; say whether that is right.
7. **The two arms where no mutant goes red** (`Beside::Crossing` and the end-to-end arm): the body says that they get a yes every time. If so, are they needed? If not, find the pair.
8. **`MeetRead::Same`** (`a-decided-meeting-passes-an-open-same-by-arguments-that-no-row-holds`): the three arguments that the row states, by reading. Is one of them false? If you can make a pair, do.
9. **The price.** Time `meet` on pairs of lines at `Sym<Interval>` before and after, and drive one document with many edges on one line (a stepped bar cut twice), counting leaves on main and on the head.
10. **The rows can fail.** Three mutants of your own, none from the body's table.

**Weigh in the style lane:** Q1 (`run_left_open` against `runs_along` against `beside`: how many places say what a run is?), Q2 (the comment over `no_run` in `line_line`), Q3, Q4 (who else relied on the first line's reading alone, or says that a caller asks beside the pose?), Q7 (`line_line`'s end, with `read`, `held`, `one` and `routed`).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts and the timings. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; one harness in geom-brep for claims 1 to 6 and the mutants; one driven document for claim 9. topo's unit-test binary takes 8 to 9 GB in rustc: build it only if a claim needs it, with `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0` and nothing beside it. Never build sweep's `all` test binary. Don't run whole suites: hosted runs have them.
- Reds that main has too: say so by name, and go on. Known: `curve_face::end_gap_edge_rows::an_end_at_the_gaps_edge_inside_the_zero_keeps_its_meeting` and `curve_pair::arc_held_rows::two_arc_held_ellipses_through_one_point_meet` (slow).
- Push rows and probes worth keeping to the branch that your session names (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
