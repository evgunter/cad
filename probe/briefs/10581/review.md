You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 10581, at the FROZEN HEAD `e76772a51198d0a6d732d2d41236496b5b129fee`, against its merge base with `origin/main`.

This is a STYLE review, and you are its only reviewer. The change claims to alter no value, and a harness compared it with main bit for bit. So your subject is whether the code is the better for it. Keep it in proportion: about 45 minutes, and no slow test sets.

**The setting.** A `Cover` (`crates/geom/src/cover.rs`) is a region that holds a curve or a face. A site is what a distance is measured from: a point, a line, or a circle. One reading answered both how near and how far the region stands from a site. The PR makes each its own reading, since most readers keep one, and it saves 11 to 16% of two of the demo documents' drives.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/geom/src/cover.rs` whole, and its tests that the PR adds.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/10581 --jq .body`, `gh api repos/evgunter/cad/issues/10581/comments`).

This brief and the body are both hypotheses. Correcting either is a finding.

## Where to look hardest

1. **Two walks where there was one** (Q1). Nearest and farthest now each match over every kind of node and piece. Is there still one home for each rule: which kinds are met with their box, which with their ball, which bound a level gives? Where the two walks have to agree on something, does anything say or enforce it?
2. **Names and doors.** There are now `nearest_from`, `farthest_from`, `distance_range`, `nearest_about`, `farthest_about` and `range_about`, over `Site` and `Around`. Would you know which to call? Is any of them, or the difference between the two families, a thing nobody needs?
3. **The circle.** `nearest_about` and `farthest_about` from a circle read both ends in one walk and drop one. Is that said where a reader pays for it, and is it right to leave?
4. **Readers.** Every caller that took one end of the pair: does each now ask for the end that it took before, and read as what it means? Search for any left (`.distance_range(..).0`, `.range_about(..).1`, a destructured pair with one name unused), in `demos`, `benches` and `tools` too.
5. **Docs.** The arguments (convexity, the shell's level, the parallelogram) moved to the reading they belong to. Is each complete where it stands now, and does any text still describe the pair?
6. **The rows.** Three are added. Can each go red for the reason its doc gives?

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- Merge `origin/main` into the head locally and compile the tests of `geom`, `geom-brep` and `topo` there: its author has not. Say what you saw.
- Push anything worth keeping to `review/an-ends-distance` (never merged). No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 80 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- a `## Style` section, with the few that matter most marked;
- MAJOR, MINOR and NOTE findings on correctness if you meet any, each DEMONSTRATED or BY-INSPECTION with a confidence;
- what you ran and what you only read.
