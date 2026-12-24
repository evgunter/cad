You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 10841, at the FROZEN HEAD `02b2c938974dd9e5a6ab5669683ae4a5bcb184dd`, against its merge base with main, `9d5bc579cf2a8eca9502690b8deea42b36f25054`. (Main has moved since and conflicts with it in two files; that merge is made at the end and is not your subject.)

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** The kernel can run on symbolic scalars, whose expressions a certificate rests on. If a computed value re-enters as a constant (a *laundering*), a certificate can be false. `crates/editor-core/tests/revalue_corpus.rs` looks for that: it builds a document at two parameter points, pairs the decisions of the two builds, and re-values each margin of the first at the second's parameters. A mismatch in the bits is a laundering. This PR changes how decisions pair. Those that a node's record does not hold (the steps of a search) now pair among themselves, question by question, and what cannot be paired is counted and pinned as *unread*.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/editor-core/tests/revalue_corpus.rs` whole; `crates/geom-core/src/sym/revalue.rs`; in `crates/geom-core/src/k_stats.rs`, `off_the_record`, `unlogged` and its kin, `read_in_turn_with`, `detached`, `with_attempts`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/10841 --jq .body`, `gh api repos/evgunter/cad/issues/10841/comments`), and the rows under `work/` that it changes.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **No laundering that the old pairing caught is missed now without a pin moving.** Plant launders of your own in the kernel, in the reader door's attempts, in unlogged scopes, in a scope inside an attempt, in an attempt inside a scope, and past a question's first difference. For each, which row goes red on this head, and which on the merge base? One that the merge base catches and this head doesn't is a MAJOR.
2. **`matched` never hides one.** It takes the longest pairing by name and re-valued bits, so a laundered step can pair with another step that happens to have its bits, or drop out while the unread count stays at its pin (one step more read elsewhere, one fewer here). How likely is that in the ten documents? Zeros are the case to look at: many margins are exactly zero.
3. **The mark is right.** `off_the_record::here` says whether a decision reaches a node's record. Compare it with what the log holds: is there a decision that it marks and a record holds, or the other way round (an escalation forwarded by `unlogged_but_escalations`, a door called inside an attempt that records its own answer, work on another thread, a panic caught in a scope)?
4. **A question's identity.** Two attempts of one read get two numbers, a scope inside an attempt none. Two questions of one name side by side pair by order: what if one build asks one of them once more?
5. **Dropping `Tie` loses nothing** that a row held: a flip on the record at a period's mark would now go red as a flip.
6. **The pins.** Each names an ε; is the count the same on another machine, thread count, or build profile? What does a lane do when a pin moves: does the message let it tell a new route from a laundering?
7. **The new rows can go red** for what their docs say.

**Weigh in the style lane:** Q1 (`steps`, `streams`, `in_step`, `matched`: is there one pairing beneath them?), Q2 (docs longer than what they defend, and history told in a test's doc), Q3, Q7. The file is long, and most of it is prose about past counts: say what you'd cut.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, at most 2 build jobs when memory is short, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading, your launders on this head and on the merge base, and `revalue_corpus` at the default ε. The author has run all ε.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/revalue-steps` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
