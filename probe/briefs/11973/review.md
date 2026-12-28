You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You review ONE unit, PR 11973, at the FROZEN HEAD that your prompt names. Your diff is `git diff origin/main...<head>` after a fetch.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** Where several cuts leave one vertex of a face, `star::order` puts their directions (*germs*) in order round it. It reads the sine between two. Main asked that sine to be nonzero, and where it was zero left a refusal on the record, although it then went on to ask whether the two run the same way or opposite ways, and answered. A *box* (a document's parameter over a range, computed on as intervals) is certified only if nothing is left open and its record is that of its *members* (one value each, at `f64`); so no box over such a vertex could be certified. This PR has the zero stand on the record as an answer (`OneLine`), and makes it a refusal only where nothing orders the two.

It is a small diff. What makes it worth a full review is that main refused every such box, so any fault behind the refusal was hidden by it: what comes AFTER the zero must now carry the certificate by itself.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11973`, `.../issues/11973/comments`).
- `docs/ERROR-DESIGN.md` E6 and E12.
- `crates/topo/src/star/order.rs`, whole; every caller of `germ_order`, `before` and `turn` (the split's, `boolean/vtxfac.rs`'s `germ_order`, the strut's, `beside_order`); `validate::decide_reported`, `same_sense`, `k_stats::gate_rejection`.
- The tracker row of the diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **What orders the two is on the record or refuses.** The body goes through the tie rules by name (`tied_germ_turn`, `strut_order`, none, `beside_order`). List every caller yourself. Is there one whose tie answers `Some(sign)` or `true` from something that a box could answer otherwise than a member, with nothing on the record: a stored flag, an index, a comparison of numbers, a list built by an earlier search?
2. **`same_sense` after a zero.** Same way or opposite: is its margin decided for every member, and can it be passed over? What of two germs whose zero sine is a germ with nearly no length in the plane (the lean)?
3. **No order changes at `f64`**, and no operation refuses or builds that did not. Drawn splits and booleans with opposite and equal germs, main against head, in both orders.
4. **A box that closes is every member's build.** Poses of your own: a cut through an inner corner where the two sides of the plane's trace are opposite at the nominal and only there; one that is opposite at all members to a zero; three and four sheets through a vertex; the plane through a vertex along two edges; germs along a curved edge. Whole records, box against members at the ends, the middle and at random. A box that closes with a member that says otherwise is a MAJOR. Volumes of what newly certifies against an independent count.
5. **The refusal that is left** is on the record once, under the name and margin it had, and no caller drops it.
6. **The rows can fail**: three mutants of your own, each alone.

**Weigh in the style lane:** Q3, Q4 (who relied on the zero being an escalation), Q7.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts. Prefer the foreground. Never end a turn with a run pending. Other agents share the machine.
- What is enough: a small crate of your own outside the workspace that uses topo's and sweep's public API and `test_support` (a probe crate to start from: `boxfinish/probe-11920-chains` at 23bddc50d96cddaf16deaafebd855ae6a090fe9b, `probe/rv-lab2/`), and topo's unit tests for the readers, by name. topo's test binary takes 8 to 13 GB in rustc: one job, `CARGO_PROFILE_TEST_DEBUG=0`. Don't build sweep's `all` test binary, and don't run whole suites: they are hosted.
- Reds that main has too: say so by name, and go on. Search `work/` for a test's name before you call it new.
- Push nothing. Keep rows and probes worth keeping as commits in your worktree, and name them in the report. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub. A MAJOR goes to your dispatcher at once, before the report.

## Report

Your final message, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.
