You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 10617, at the FROZEN HEAD `652928a7615ee1de9c1b9521b9f21e97fd05fc37`, against its merge base with main, `cc38bd4eac3e8f48d802a847de633ce8c971abe4`.

This is a STYLE review with four claims beside it. You are its only reviewer.

**The setting.** `set_face_surfaces_describing` (`crates/topo/src/attach.rs`) moves faces onto new surfaces and re-describes the edges it is handed. An edge has a chart row (a pcurve) on each of its two faces, stated over the edge's curve and the face's chart. The door used to compare the listed curve's numbers with the stored one's to say whether a row on a face that keeps its chart still stands. The symbolic scalar cannot answer that, so a build over a parameter box dropped rows that `f64` kept. Now the listing says it: `Redescription::Restated(description)`, whose curve the door reads off the stored edge, or `Redescription::Own(spec)`.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, and the larger half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/topo/src/attach.rs`: `set_face_surfaces_certifying`, `set_face_surfaces_restating`, `carried_redescriptions`, `Redescription`; the listings in `offset_axial.rs`, `offset_together.rs`, `replace_face.rs`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/10617 --jq .body`, `gh api repos/evgunter/cad/issues/10617/comments`).

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **`Restated` is never said of an edge whose curve, interval or ends moved.** The one production place that works it out is `offset_axial`'s `stays` (both charts stay, neither end solved again); there the curve worked out just above it is dropped for the stored one. Can `carrier`, `t0` or `t1` differ from the stored there (`forward_window`, a hyperbola's `arc_ends`, a closed edge)? If so, what is built?
2. **No producer says `Own` of a curve that it restates**, so no row is dropped that main keeps. The author counted over the fast suites. Read the producers yourself: `offset_together` and `replace_face` with a face that keeps its chart, `cap`, `shell`, `split`, and every other caller of `set_face_surfaces_describing` and `_certifying`.
3. **What stands is right.** A row on a kept chart stands on any `Restated` edge, whatever its new description says. Is there a restatement that makes the old row wrong (a description that moves to another key of the same chart, a seam's edge that has both its halves on one face, `at_rest`'s re-keying)?
4. **The two rows can go red** for what their docs say. Make the two mutants: `Own` keeps its rows, `Restated` drops them.

**Weigh in the style lane:** Q1 (does another door still keep or drop rows by comparing curves: `set_edge_curve`, `geometry.rs`' `carried`, `merge_faces`, the pcurve pass?), Q4 (what still cites the old rule: search `same_value`, `restate`, "keeps as found", and the prose of the doors), and Q5 (do the names `Restated` and `Own` say what they are to a caller who has not read this PR?).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading, and claim 4's mutants on `topo` with the named rows. The author has run the suites; don't run them again.
- Push rows worth keeping to `review/restated-edges` (never merged). No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 120 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
