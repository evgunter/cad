# Review: a piece of a rest is measured only against the stops near it (FULL)

Read `CLAUDE.md` first, and `docs/prompts/reviewer-style-lane.md` in full: that page is the second half of this review, beside the claims below.

**PR 10325**, `embed/a-piece-reads-the-stops-near-it`, at the frozen head `c3d069be1628c234c328b3b291f6fdd95cef750b`. It stands on main at 42074334802. Read the diff against main, from the merge base.

Read the PR body; the tracker row; `clears_every_stop`, `clear_of_stop`, `clear_of_boundary`, `stop_clear`, `NearPiece`, `Ball`, `Reach` and `StopError`, with every caller (`crates/topo/src/cell_region.rs`, `crates/topo/src/clearance/part_distance.rs`, `crates/topo/src/injective.rs`); `NearRun` (`crates/geom-brep/src/extent/near_run.rs`); and the cover's `distance_range` (`crates/geom/src/cover.rs`).

**Terms.** A **stop** is an edge or a vertex of a face's trim, and its **error** is how far it may lie from the trim as the kernel reads it. A **piece** is a stretch of an edge, or a point, beside a face. Its **set** is a connected part of the face's carrier that lies within a stated reach of it. A set that is clear of every stop lies on one side of the trim, and one point of it says which. So **a stop dropped wrongly is a wrong side, with nothing to show it**. A **near run** brackets how near two edges come, by cutting them in pieces.

## Claims to falsify

Hypotheses about the tree, not findings. A correction to one is a finding.

1. **The ball holds the set**, for every piece that a caller can hand in: every carrier, a long arc past a half turn, a periodic span, a point, a piece whose cover is loose or missing, at `f64` bounds and wide ones. The middle that the ball is about and the piece that the cover is of are the same piece's.
2. **A stop that the ball clears, the set is clear of**, past the stop's error, for each kind of stop, on the far side of a closed carrier too. `clear_of_stop` asks on other rows than the run did: say whether the two tests agree on what clears, for a stop at the band and for one with a certified error.
3. **The early exit only gives up.** `run.high()` is the distance of a pair of points of the two, and nothing that a later cut could clear is lost by it. Look at a wide enclosure, where the high end does not clear and a narrower low would. If a verdict can move, say how far that reaches: is it a refusal of a body that main accepts?
4. **The first look at the vertices** has the same force as the exit, no more.
5. **What it writes to the decision log and the K samples** did not become a finding for a reader: a margin in the band is now read at points found on the way (`NearGap`, the ball's rows). Say who reads those records.
6. **Every caller is the better for it**: a cell's patch, a near set, a path of the chart, a rest's piece. Find a face where the ball never clears and is asked for nothing, and say what that costs.
7. **"No answer moves"** rests on a comparison made over rows and the tour. Look for a class that neither holds, and try it: long thin faces, a piece longer than the face is wide, a trim with a hole beside the piece, a stop at the band beside ones with errors, a seam used twice.
8. **The rows can go red**: mutate each term yourself. Two mutants are said to cost only time. Is a row owed for that?
9. **The docs, the tracker row, `docs/predicate-dimension-audit.md` and the PR body** say what is true on this head.
10. **Would you have built it so?** One test for a stop, one ball, one exit. Look for what else asks a stop's distance and still does it its own way.

## Runs

Your probes and mutants only. One `CARGO_TARGET_DIR` outside the checkout; one build at a time; no slow set, no hosted run. Push probes to a branch of your own, `embed/a-piece-reads-the-stops-near-it-review-<random>`, and nothing else anywhere.

## The report

Send it to the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 180 lines, then end your turn. **Never name your model**, in the report or a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict**: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings: each claim answered (held, falsified, could not tell); each MAJOR marked DEMONSTRATED or BY-INSPECTION; each finding's class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style lane sets, naming which of its questions you exercised;
- **spec deviations**, reported and not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against only read, and the wall-clock time taken.

Begin the first line with `STOPS NEAR REVIEW` and nothing else identifying.
