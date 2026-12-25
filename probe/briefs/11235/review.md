You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11235, at the FROZEN HEAD that your prompt names. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** The kernel certifies a document over a box of parameters. It runs once on numbers (a member, `f64`) and once on enclosures (`Interval`, or `Sym<Interval>`, which carries the expression, so that a margin that is identically zero is decided `Zero` at any width). ε is the band's zero and Kε (K = 10) its escalation: a value between the two is undecided. `curve_pair::meet` says where two spans of edges meet. By rule C5 (`crates/geom-brep/README.md`) an overlap no longer than the escalation is one meeting, and a longer one is a run. Two arcs of one conic are read by the length of their overlap since PR 10984; two lines whose overlap the pose left undecided were read at a few points, one of which can lie in no overlap. This PR reads those lines by their length too, with the arcs' reader, and says that no refusal by the length is final.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/geom-brep/README.md`, C5 and what it says of runs.
- `crates/geom-brep/src/curve_pair/runs_along.rs` whole; in `curve_pair.rs`, `meet`, `closed`, `by_either_way`, `posed_meetings`, `Found`, `one_meeting_holds_one_end`; in `curve_pair/pose.rs`, the module docs on two lines, `Laid`, `line_line`, `Pose::Run` and `Pose::Coincident`; `Span::witness_params` and who still calls it.
- `geom_core::k_stats`: `ask`, `step`, `straddle`; `Indeterminate::a_split_may_decide`; `solved::Reach`, `Margin::less_reach`, `Margin::plus_reach`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11235 --jq .body`, `gh api repos/evgunter/cad/issues/11235/comments`), and the rows of `work/` in its diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **Both lengths are true of every member.** `Laid::length` takes the larger of the two lines' lower bounds and the smaller of their upper ones. Each is the member's own overlap, also where the two lines part by up to the band, where the directions differ in the last bits, where the spans run opposite ways, and where the noise `m`, `n` is charged. Can `below` pass `above`, and what does `run_of` say then?
2. **A run said of a box is a run of every member, and "none" is none of any**, and a member's own answer never contradicts the box's. Look at the middle that a run is given (`middle()`, the pose's `mid`): is it inside both spans at every member, by the reading that the callers rely on?
3. **Dropping the witnesses loses nothing that the length does not answer**: no run that main finds by a point is now none, and none that main finds is a run that is not there. The body names 4 readings at 1e-9 and 90 at 1.37e-12 that are refused now. Is there a kind of pair that it does not name? Two lines whose pose is `Coincident` though they part past their ends; a span shorter than ε; a span wholly inside the other.
4. **Two edges that share a corner which the box moves meet there alone, at any width, over `Sym`**, though no mutant holds the row. Which way of stating the two edges breaks it (a corner by two spellings, a direction not normalized the same way), and does a document state it so?
5. **A refusal by the length is never final, and that is right**: where one is final on main, some smaller box can answer. The body says that an ellipse's never closes: what does that cost a drive, in splits, against main? And is what is LOGGED not final, in each caller that wraps this question (`MeetRead::Meets`, `by_either_way`)?
6. **`plus_reach` in place of `decide_lengthened`** gives the same runs, nones and refusals for the arcs.
7. **Nothing open stays beside an answer**, and nothing that was open is lost: `Ok(None)` still refuses with the ends' own open readings.
8. **The docs say what holds**: the module docs of `runs_along.rs`, `RunRead`, `posed_meetings`, `Found`, C5 in the README, `docs/predicate-dimension-audit.md`.
9. **The rows can fail**: two or three mutants that the body does not list.

**Weigh in the style lane:** Q1 (`Laid::length` beside `Common::length`, and the pose's own decision of the overlap (`Pose::Run`) beside the same question asked again of the same length), Q2, Q3, Q5, Q7 (`Coincident { sense, run }`, whose `run` may turn out to be none).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; one randomized hunt of your own at `meet`, two spans of one line (and nearly one line) in both orders and both senses, at `f64`, `Interval` and `Sym<Interval>`, at ε 1e-9 and 1.37e-12, a box against its members, on draws that are not the author's (long lines far from the origin, spans that share a corner symbol, spans stated the other way round, one span inside the other); the same hunt on two arcs, small, for the finality; the mutants; one count, main against head, of answers in both directions. `geom-brep` is enough to build. Don't run whole suites: they pass.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/short-overlap` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
