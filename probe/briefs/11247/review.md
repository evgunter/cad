You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11247, at the FROZEN HEAD that your prompt names. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** The kernel certifies a document over a box of parameters. It runs once on numbers (a member, `f64`) and once on enclosures (`Sym<Interval>`), and certifies the box only where the two leave the same record of decisions and nothing undecided. An undecided reading (an "escalation") has the box split. Before a Boolean reads a pair closely (an edge against a curved face, `reduce::examine_pair`; two faces for the section certificate, `ops::walk_pairs`), it asks whether some direction holds the two apart (`separating::apart`). Over a wide box that test may stay undecided, though the pair is then read whole and answered. This PR drops what the test left undecided where the pair's own reading answers for the pair and rests on nothing undecided (`separating::screened`, `Screen::read`, `k_stats::rests_undecided`).

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/ERROR-DESIGN.md`, E6 and E12.
- `crates/topo/src/separating.rs` whole; in `boolean/reduce.rs`, `examine_pair`, `CurvedEvent`, `curved_face_arm`, `settled_on_locus`, `read_lying_in`, `read_then_requeue`, `settle_deferred`; in `boolean/ops.rs`, `walk_pairs`, `pair_verdict` and its readers; `kept_reading.rs`.
- `geom_core::k_stats`: `read_candidate`, `Wanting`, `leave_once`, `Frame::rests_since`, `rests_undecided`, `read_in_turn`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11247 --jq .body`, `gh api repos/evgunter/cad/issues/11247/comments`), and the rows of `work/` in its diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **What is dropped is owed by nobody.** Where the test's undecided reading is dropped, a member that the test parts would leave the same record as the box: the same verdicts, contacts, splits and later questions. Look at everything that `examine_pair` does after the event (`accept_last`, `in_face`, `lying_in`, the requeue) and at what `walk_pairs` hands on.
2. **"Shares a point" is true of every member**: each of `Recorded`, `Lies { recorded: true }`, `Along { recorded: true }`, `Pierce` and a certified `SectionRefusal::Loop` names a point that both items hold at every member, near enough that no member's test parts them (the pads against the zero and the escalation band).
3. **"Clear" is every member's answer**: a pair read clear over the box, with nothing undecided, is clear at each member, also where an event recorded elsewhere is what clears it (`evented`).
4. **What several pairs share is not lost with one of them**: the directions proposed to all (`OperandAxes`; since the last commit they are asked for ahead of the test, on the record, and `an_axis_left_undecided_outlives_the_pair_that_asked_first` holds it), the covers, the held readings (`Kept`), a reading first asked inside a test that is then dropped, or inside a reading that is kept. In both orders of the pairs, with the first shown apart, answered, and unanswered.
5. **`rests_undecided` sees every way in which a run can rest on something open**: an escalation of its own, one shared and left by an earlier asker, an unread candidate inside, a reading inside `asked_bare`, `read_in_turn`, `sealed` or `detached`, and a run that answers with `Err`.
6. **`answers_for_the_pair` sorts the events rightly**, `Deferred` too, and no other caller keeps a pair for later without saying so.
7. **At `f64` only `SeparatingRead::Apart` leaves the record**, and no operation's result moves.
8. **The docs say what holds**: `Screen`, `rests_undecided`, `read_candidate`'s contract, `OperandAxes`, the body's list of the test's other callers.
9. **The rows can fail**: two or three mutants that the body does not list.

**Weigh in the style lane:** Q1 (`Screen` beside `census::stand_clear` and beside `read_in_turn`: three ways of holding an attempt off the record), Q2, Q3 (`a_pair_read_again_later_is_not_answered` restates a match), Q5, Q7.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; one randomized hunt of your own over whole Booleans (two bodies, at least one with curved faces, union, subtract and intersect, one of them moved or one length boxed): the box's record and refusals against those of its members, and main against head, in both directions, at ε 1e-9; the mutants; the chosen poses of claims 3 and 4. `topo` with the bodies that its own tests build is enough; use `editor-core` only for a document that you need. Don't run whole suites: they pass.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/screened-pair` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
