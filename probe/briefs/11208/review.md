You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11208, at the FROZEN HEAD that your prompt names. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** The kernel certifies a document over a box of parameters. It runs once on numbers (a member, `f64`) and once on enclosures (`Interval`, or `Sym<Interval>`: an interval beside the expression that made it), and certifies the box only where the two leave the same record of decisions and nothing undecided. The census (`crates/topo/src/census.rs`) asks how two straight edges' interiors meet, by a chain: are they parallel (the *screen*), then do they cross (`crossing_run`), or lie along each other (`collinear_run`). Over a box the screen can be open though every member says "nowhere". This PR makes the chain one question of the reader door, `CensusRead::EdgesMeet`, whose definite "nowhere" is recorded alone and drops what was open beside it. An earlier head of it dropped too much (a shared length of zero beside any open screen, which two square edges always have); the body says how that was cured. **A false "nowhere" is a wrong certificate, so claims 1 and 2 are the heart of this review.**

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/ERROR-DESIGN.md`, E6 and E12.
- `crates/geom-core/src/k_stats.rs`: `ask`, `step`, `read_in_turn_with`, `Answer`, `Answered`, `Says`, and what makes an escalation final (`terminal_sliver`), `Indeterminate::in_band`.
- `crates/topo/src/census.rs`: `ee_meeting`, `ask_past_a_definite_no`, `parallel_overlap`, `no_run`, `no_crossing`, `crossing_or`, `crossing_run`, `parallel_reading`, `collinear_run`, `projected_overlap`, `overlap_gap`, `collinear_overlap`, and every caller of `ee_meeting` and `parallel_overlap`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11208 --jq .body`, `gh api repos/evgunter/cad/issues/11208/comments`), and the rows of `work/` in its diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **No box says "nowhere" where a member meets.** Take the doc of `ee_meeting` line by line: for each thing left open, the member at which it comes out one way and the other, and a member whose own reading is in the band. Then hunt: pairs in space and in a plane, boxes from 1e-11 to the edges' own lengths, an edge that shortens to nearly nothing over the box, square, nearly parallel, end to end, sharing a point by key and by place, both orders, at `Interval` and at `Sym<Interval>`. Your own generator, not the PR's.
2. **`no_crossing`'s three ways, each alone.** (a) `SharedRun::Apart`: is a gap over the run, or projections that part, really the absence of a crossing for a pair that is NOT parallel at the member, where the run was read as if it were? What of a run whose ends come out in the other order at some members? (b) the tilt in the band at every member: the argument from `Kε` across the other's line, at the exact threshold, with the lever that `parallel_reading` uses. (c) the crossing's own reading.
3. **What is dropped is only what may be.** `ask_past_a_definite_no` drops every reading inside its closure beside a "nowhere". Does anything else get asked in there, or rest on one of them later? The callers that acted on "an escalation is on the record" before (`PairReads`, a pair that is read in place, the backstop): does each still do right where nothing is left?
4. **A question that nothing answers** is one escalation, final only where each open reading is. `EdgesBeside` went from a proof off the record to a reading that is held: can that now make a document split without end, or refuse where main answered?
5. **A member's record is its box's**: the verdicts and their order, for each of the answers, `RunStart`/`RunStop` included, both orders of the pair.
6. **No answer at `f64` moves** but the record's names: main against head on drawn pairs and on a corpus of bodies' censuses.
7. **The rows can fail**: two or three mutants that the body does not list. And the row that was REPLACED (`an_own_pair_that_escalates_and_finds_nothing_is_read_in_place`): does what stands in for it hold the same thing?
8. **`EdgesCross` is gone everywhere**: names in tests outside `topo`, in the demos, the ledger, the words of a refusal, pinned digests of the record; `mate9_crossing_rung` and `census_words` are changed by hand.

**Weigh in the style lane:** Q1 (`collinear_overlap`, `parallel_overlap`, `ee_meeting`: three doors over the same readings, two of them under one name), Q2 (the doc of `ee_meeting` carries a proof by cases), Q3, Q5, Q7 (`SharedRun::Apart` and `NoLength` record alike: is the difference then safe to act on?).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; one randomized hunt in `topo` for claims 1, 2, 5 and 6 at ε 1e-9 and 1e-6 (topo's unit-test binary is large: `-j 2`, and add your rows once); the mutants on `census::two_edges_asked_once_rows`. Don't run whole suites: the hosted runs are in the body, the slow ones still to come.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to the branch that your session names (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
