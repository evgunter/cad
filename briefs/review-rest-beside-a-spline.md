**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.** Work alone: read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator. Your probe branch is `embed/rest-beside-a-spline-review-` followed by six random hex characters you generate now. Open no PR, comment on none.

## What you are reviewing

**PR 10176**, `embed/rest-beside-a-spline`, at the frozen head `3db7cf562b72ccc3579b5dccbef58eea6f18d0f8`. It is stacked on PR 9999 at `97333fa7298b30f5006138b1e7b91e1bc576f904` and on PR 10051 at `248b568bda`, each with a review of its own. Its own commits are `git log --first-parent --no-merges -p 97333fa7298b30f5006138b1e7b91e1bc576f904..3db7cf562b72ccc3579b5dccbef58eea6f18d0f8`; read the merge `93f5e335cb` too, for how it joins them (the chart path takes the near ask's place). The kernel change is in `crates/topo/src/clearance/part_distance.rs`: the gap between a piece's hull and a cell's net along a direction (`piece_off_cell`, `off_cell`, over `support_gap`), and the cut a pair takes beside a spline face (`cut_of`, `bend_in_the_way`).

Read the PR body; every tracker row it carries; `part_distance.rs` from its head to the cells' search; `support_gap` and its other callers; the restriction of a spline's net to a cell, its weights included; the cover of an edge's piece on every carrier kind; `[topology.tiers]` in `docs/DESIGN.md`.

**Terms.**
- eps is the tolerance (1e-9 m by default); the **band** is eps to 10 eps.
- A **part**, or the **rest** of an edge, is asked that it stand more than the band from another face *as trimmed*. The reading is **from below**: too great a distance is a wrong verdict, too small a one costs time or refuses a valid body.
- The **cells**: the face's window and the edge are cut into pairs of a piece and a cell, each pair's distance bounded from below, until every pair clears or the cuts are spent.
- A **cover** or **hull** is a set of points whose convex hull holds the piece, or the cell of the surface.

## What is at stake

**A pair cleared that is within the band**, or that crosses, is a silent wrong verdict: a MAJOR; demonstrate it. Say what of this main asks today and what only the unwired rest ask will. A body that main decides and this head does not is a MAJOR where an ordinary body meets it.

## Claims to falsify

The dispatcher's statement of what the unit asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **Each hull holds its content**: the restricted net of a cell, rational weights near zero or far apart included, a cell over a knot, a crease, a degenerate side; the piece's cover on a line, a circle, an ellipse, a spiric, a spline, over a long span. Sample both. At `Interval` and at `f64`: whose rounding is in the bound?
2. **Any direction gives a distance from below.** Check the arithmetic that turns the two supports into metres, a direction that is not exactly a unit, a zero direction, one that is no number.
3. **The direction is a choice and nothing more**: no value of the uncertified nearest-point search reaches a verdict but through the certified gap.
4. **The cell's trim**: a cell outside the trim is dropped only where it is shown outside, and the gap to a cell on the trim is to the untrimmed surface, from below.
5. **Any cut is sound**: the two halves cover the pair, whichever is cut; the search ends; the stall count still means what it says with cuts that do not gain at once.
6. **The cut rule helps where it says and costs nothing elsewhere.** Find a pair that takes more cuts than the parent, on a spline and on an analytic face (where the rule should not act at all), and a body whose time rises.
7. **No premise about the surface**: the author says a second sheet, a fold or a crease needs none since it is in the net. Attack it with each.
8. **Nothing moves but from undecided to decided**: compare the doors over every body you can, with the parent.
9. **What still refuses**: the tour's teapot, by the author because its face's trim has no certified error. Is that the reason, or does the reading stop short for one of its own?
10. **The rows can go red.** Re-run the author's mutants by their definitions. Your own: a hull short of one point; the weights left out; the direction's length left out; the gap read from above; a half dropped; the piece's error left out of its cover.
11. **The docs, the tracker rows and the PR body** say what is true on this head, and the module's first page describes the reading order.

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

Begin the first line with `REST BESIDE A SPLINE REVIEW` and nothing else identifying.
