You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE unit at the FROZEN HEAD that your prompt names. It has no pull request yet: it is stacked on PR 11737, which is reviewed. Your diff is `git diff 06d75d6dd300fa2fea405b97e2a56f016c42a3cf <head>`, and nothing of PR 11737 is yours to review, though you may correct it.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** A drive certifies a leaf (a box of the parameters) only if the replay over the box holds the same decision record as the witness, the build at the nominal in `f64`, and leaves nothing undecided. An undecided margin is on the log as an escalation. Some questions end with no margin and so with no escalation: a search's candidate that no reading decides (`CandidateRead::Unread`) and a question of the reader door that runs out (`DoorRead::Unanswered`). On main, where the witness and the leaf leave the same one open, the records agree and the leaf certifies, though another member may answer it and be built otherwise. This unit makes an open question split the leaf, whatever the witness holds, and lets a witness that holds one refuse the drive once, before any leaf. It is a soundness rule. What it risks is on both sides: an open question that it still does not see, and a document that loses its certificate over a question that no answer rests on.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/ERROR-DESIGN.md`, E6 and E12.
- `crates/editor-core/src/drive.rs`: the module's doc, `witness_build`, `does_not_build` and every caller of either, `certifies`, `classify_replay` whole, `open_question`, `log_read`, `compare_at`, `Comparison`; `resolve::vdiff` and `record_in`.
- `crates/geom-core/src/k_stats.rs`: `Mark`, `read_candidate`, `screen_candidate`, `CandidateRead`, `DoorRead`, `unanswered`, `ask`, and what `sealed`, `splice*`, `supersede`, `relog`, `dropped_under`, `step` do to MARKS and to an `Unanswered` verdict.
- The two rows of `work/boxfinish` that the diff closes, and the one that it opens (`a-search-that-runs-out-costs-…`).
- The author's body: `probe/briefs/open-question/body.md` on the briefs branch, beside this brief.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **`open_question` sees every question that a replay leaves open without an escalation.** Look for one that it does not see: a mark or an `Unanswered` verdict taken off the record by a door that drops, supersedes or relogs a run, while the answer behind it was used; a search in topo, sweep, geom-brep or geom that goes past an unread candidate with no mark at all; a question asked in a node's preparation and recorded on no node; a node whose value is held from an earlier leaf or taken from a cache, whose record is not this run's. For each: is there a document, or a planted record, that certifies over it?
2. **A leaf is split where it should be, and refused where it should be.** The order in `classify_replay`: the escalation log first, then the open question unless a decision turned at the node, then the error's arms, then the comparison. With both runs open alike, a turn ahead of it, a turn behind it, a node that fails, a node upstream that is `Upstream`, an assertion: is what comes out right each time? A leaf that is refused for good where a split would have certified it, and a leaf split to the budget where the refusal was known at once, are both findings.
3. **"A witness that leaves one open refuses the drive once."** Is that right for every such question? A candidate may be left unread at the nominal by a search whose caller refuses on it, takes the careful side, or never uses it. The new row lists the searches. Take three that a user's document can reach (an off-axis torus against a ball or a rod; a flush pair on splines; a face for which `FACE_POINTS` finds no point), author the document through `editor-core`, and say what main answers for a small box and what this head answers. A document that main certifies RIGHTLY and that this head refuses is a MAJOR, unless its certificate rested on the open question.
4. **Who else builds a witness.** A range's admission, sensitivities, Monte Carlo, the Python door, the viewer: which of them now refuse, with which sentence, and is "the witness build gives no answer at X: …" true and useful in each? Does the refusal reach a user as a dead end where they could have had an answer?
5. **"Assertions and outlines that nothing reads are left out, as they are of the certificate."** `certifies` decides it: same set in the witness's check, in the leaf's, and in the comparison?
6. **What it costs**: "no certificate in editor-core's fast set". Run the drive documents whose certificates are pinned only in the slow set, two of the tour's (`demos/tour`, `lanes_at_the_nominal`), and the corpus documents' witnesses, and count the open questions by site.
7. **The rows can fail.** Mutants: `open_question` without its candidates; without its unanswered half; the turn's exception left out; the witness's check before `first_unusable`; the `certifies` filter left out of the witness's check. Which survive?

**Weigh in the style lane:** Q1 (`open_question` beside `log_read` and `Comparison`: is "what does this record leave undecided" now asked in three places?), Q2, Q4 (who still says that two unread alike certify: docs, ERROR-DESIGN, other rows of `work/`, the variant's name `WitnessDoesNotBuild` for a witness that builds), Q5, Q7.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; one harness in `editor-core` for claims 2 to 6 (built once at the diff's base and once at the head); the mutants on the rows of `drive.rs`. Don't run whole suites: hosted runs have editor-core's fast set at three ε and its slow set on this head.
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
