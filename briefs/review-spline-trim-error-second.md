**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.** Work alone: read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator. Your probe branch is `embed/spline-trim-error-second-` followed by six random hex characters you generate now. Open no PR, comment on none.

## What you are reviewing

**PR 10153**, `embed/spline-trim-error`, at the frozen head `@@HEAD@@`. @@DIFF@@ The change gives a stop of a spline face's trim a certified error (`EdgeErrors`, `StopError` in `crates/topo/src/cell_region.rs`), read in `geom_brep` off the face's own pcurve row of the edge.

Read the PR body; every tracker row it carries; `cell_region.rs` down to its tests; the spline face's point door (`spline_region`, `spline_trim`: which curves its parity counts, and what closes a joint); the pcurve cache's envelopes and `PcurveCertificate::envelope`'s doc in `crates/geom-brep/src/pcurve_cache.rs`; `[topology.tiers]` in `docs/DESIGN.md`.

**Terms.**
- eps is the tolerance (1e-9 m by default); the **band** is eps to 10 eps.
- The **trim** is what bounds a face; a **stop** is one of its edges or vertices, `C(t)` in space.
- A spline face's side is told in its chart, by crossings with each edge's image `P(t)`: so the trim as READ is `S(P(t))`, and at a joint whatever closes the two images.
- A stop's **certified error** bounds how far the trim as read may lie from the stop. A cell or a run clear of every stop by more than its error is placed on one side.

## What is at stake

**An error read too small** places a cell or a run on the wrong side: a silent wrong verdict. A MAJOR; demonstrate it. Too large an error only leaves things undecided.

## Claims to falsify

The dispatcher's statement of what the unit asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **The error is of the trim as read**: `sup |S(P(t)) - C(t)|` over the edge's whole span. An edge exactly on the carrier whose image lies 2 eps along it reads no less than 2 eps.
2. **It is a bound at `Interval`**, over the brackets of the row, the carrier and the chart as stored, for every class of row: iso, arc rim, fitted, general, rational weights, a periodic row. Sample it densely. Is any `f64` envelope trusted?
3. **Both directions**: every point of the trim as read has a stop within its error, the closing segment and the meet at a joint included.
4. **The row is the right one**: an edge used twice by the face (a seam, a closed channel), the other face's row, a row whose span is not the edge's, a row kept through a move, a replaced surface.
5. **A vertex's error** covers what the door reads there, on a corner, a crease, a collapsed side, at a period.
6. **The door's own band** still decides what it did: which stations are now within its zero, and is any side named there?
7. **Where there is no error the stop stays at the band**, and the count of such stops by cause is right.
8. **One home**: the envelope is not written a second time, and the certificate's own check reads the same one.
9. **Nothing moves but from undecided to decided**: compare the doors over every body you can, with the parent commit.
10. **Cost** of the reading, on a face of many spline edges.
11. **The rows can go red.** Re-run the author's mutants by their definitions. Your own: the span halved; the envelope at `f64`; the joint left out; the other use's row; the edge's distance from the carrier in place of the image's from the edge.
12. **The docs, the tracker rows and the PR body** say what is true on this head.

## Fixes to confirm

This is the unit's second review, after its fix pass. You review the whole unit, and not only what the fix pass changed. The first review's findings that were taken are below. For each, say whether the fix holds, whether it covers the class and not only the instance, and whether it made a new defect of the same kind.

1. **MAJOR: an edge that the face uses twice (a strut, a seam) was no stop and entered no error**, since the face lies on both sides of it. But the door counts parity between its two rows' images, so where the two rows differ a cell of the face in the gap between them read `Outside`. It was shown on a planted pair of certified rows, at gaps of 0.3, 0.6 and 0.9 eps with their ends alike. No door mints such a pair today. A cell there is to read `Undecided` or `Inside`, and a strut or a seam whose rows agree is to keep its cells decided. How it was mended: @@M1@@
2. No row held the span comparison in `edge_error`; none had a joint whose three readings differ; none went red where the net's envelope stops rounding up.
3. A doc said that the certificate's own check is the fitted lane's only caller, and rested a premise on that.
4. `StopError::Certified` had two meanings by the kind of face. The certificate and its error dispatch on the row's class apart. What the fix pass did with each: @@STYLE@@
5. Three sentences of the tracker rows and the body were untrue, and cells also go from decided to undecided (95, where the chart lies 12 to 15 eps off its edges).

Do not look for the first review's report: it is not yours to read until you have reported.

## Runs

Reviewer runs are unique signal only: your probes and mutants, and the author's mutants re-run. One `CARGO_TARGET_DIR` outside the checkout; `CARGO_BUILD_JOBS=3` for sweep; one build at a time. Do not run the slow sets whole, and dispatch no hosted run. Launch a run longer than ten minutes detached and poll it. Push probes to your own branch only.

## The report

Send it to the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 180 lines, then end your turn. **Never name your model**, in the report or a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict**: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings: each claim answered (held, falsified, could not tell); each MAJOR marked DEMONSTRATED or BY-INSPECTION; each finding's class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style lane sets, naming which of its questions you exercised;
- **spec deviations**, reported and not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against only read, and the wall-clock time taken.

Begin the first line with `SPLINE TRIM ERROR SECOND REVIEW` and nothing else identifying.
