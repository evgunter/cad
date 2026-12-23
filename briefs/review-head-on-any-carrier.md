**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.** Work alone. Another reviewer may be reading the same head: read no other branch, report or probe of this unit, and message no session but the orchestrator. Your probe branch is `embed/head-on-any-carrier-review-` followed by six random hex characters you generate now. Open no PR, comment on none.

## What you are reviewing

**PR 9999**, `embed/head-on-any-carrier`, at the frozen head `97333fa7298b30f5006138b1e7b91e1bc576f904`. It is built on another unit, `embed/rest-feet-run` at `9f57c4e773f`, which has its own review. So read

    git diff 9f57c4e773f 97333fa7298b30f5006138b1e7b91e1bc576f904 -- crates/topo/src/cell_region.rs crates/topo/src/clearance.rs crates/topo/src/clearance crates/topo/src/surface_stratum_rows.rs crates/topo/src/rest_rows

That also shows a few hunks main brought in after that commit (the cone's apex plane and its docs in `cell_region.rs`, a sphere's pole in `foot_station`): `git log -S` tells them. The unit's kernel change is `Feet`, `chart_place`, `settle`, `path_beside`, `within_by_path` and `piece_within` in `crates/topo/src/clearance/part_distance.rs`, and `FacePath`, `path_on_face` and `side_of_station` in `crates/topo/src/cell_region.rs`. `by_feet` and what only it reads are the other unit's; the shared steps `clears_every_stop` and `side_of_station` are in your scope as this unit uses them.

Read the PR body; every tracker row the branch carries with `head-on-any-carrier` in it; `part_distance.rs` from `Split` through `path_beside`, with `head_level`, `farthest_from_edge` and the strata before the path; `cell_region.rs` down to its tests; `crates/topo/src/spline_region.rs`'s chart placement and how a spline face's trim is stored; `injective::rect_jet`; what the diff deletes; `[topology.tiers]` in `docs/DESIGN.md`; and "The embedding question" in `crates/topo/README.md`.

**Terms.**
- ε is the tolerance (1e-9 m by default); the band is ε to 10ε; the **level** is 11ε.
- An unshared edge that meets what two faces share has a **head**, the stretch from there that is within the level of the other face, read from above, and a **rest**, which must be more than 10ε from it, read from below.
- A head is cut into pieces, each decided by one of the **strata** of the face's closure: a vertex, a boundary edge, or the face's interior. The unit replaces the last.
- The **trim** is the face's edges and vertices, its **stops**; a **seam** is none.
- A **path** is the image on the face's carrier of a straight segment of its chart.

## What is at stake

**A head decided over a stretch that is not within the level of the face *as trimmed*** is a stretch nobody asks about afterwards: once the rest ask is wired, an edge that dips through the face there, or stands past its trim, is passed in silence. That is a MAJOR; demonstrate it. A head that stops short refuses a valid body, once wired. Nothing calls the head on main today; the spline station placed by its chart point does ship.

## Claims to falsify

The dispatcher's statement of what the unit asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **`path_beside`'s bound holds**: the piece `c` and the path `p`, taken at the same parameter, are never farther apart than the greater of their distances at the two ends plus half the range times the greatest turn of `c' − p'`. Derive it. Then press it: a crease of either inside the range, a jump in a derivative at a knot, a partial read over a rectangle one place wide, a rate that vanishes, a chart near a pole, an axis or an apex, a path that goes the whole way round.
2. **Nothing rests on the feet.** A search that ends anywhere, a closed form read where its angle is loose, a place outside the face, two ends on different sheets: does each cost only length?
3. **A path that misses every stop past its error, with one point in the face, lies in the face.** The argument is that each frontier point of the face's region of the chart maps to the trim. Is that so within the stop's error, when a face's trim is stored twice, as a curve in space and one in the chart? On a face with a seam, a wrap edge, a collapsed side, a hole, or a whole closed surface with no trim at all? Is a seam ever a frontier, or a frontier ever taken for a seam?
4. **The path is what is cleared.** `clears_every_stop` is given the chord and the bow. Does the bow bound the whole path, on each carrier, and is the chord what `NearPiece::chord` says when its ends are close?
5. **The station.** A spline's is placed by its chart point and not in space. Which band does that door decide at, and is its answer about this sheet? Did the change move an answer that ships? On an analytic face the point in space still says it: is each such chart one-to-one there, a spindle's sheet and a ring torus's inner side among them?
6. **A path led on.** The lead and the path share an end, both miss the trim, and the lead's far end is in the face. Is that enough, on every chart, and is each lead cleared by its own bow?
7. **Seams.** A foot on one end of a closed spline's domain is moved to the other when nearer its neighbour. Can that join two places that are not one point? What does a piece across a seam do, and a piece along one?
8. **The middle reading** stays: the middle's distance to one point decided on the face, plus the piece's reach. Is it still a bound for the whole piece?
9. **Nothing was lost.** Compare heads before and after over the old readings' cases: is any head shorter now, on any analytic carrier, at any pose or scalar? The author reports every head at its leave in closed-form cases; check the ones the table does not hold, a concave cone or torus, a trim close beside the path, a foot across a seam.
10. **What stays undecided**, and on which side: a window read through a motion, a spindle sheet beside its axis, a spline with a collapsed side, a steep edge at a spline's corner. Is each filed, with its cause right?
11. **The deleted code** had no other reader, and its docs' claims are neither left behind nor lost where they still hold.
12. **The rows can go red.** Re-run the author's mutants by their definitions. Your own: the bow halved; the ends' distances taken as the lesser; the path's rate read at its ends alone; one stop left out; the lead's own clearance dropped; the station read `Inside` when undecided; the level raised to 12ε; the seam's twin taken without its distance.
13. **Cost.** 15 ms a head on a spline and 40 on a plane, by the author. Find a head that is dear: a long trim, a dense net, an edge that leaves at a small angle.
14. **The docs, the tracker rows and the PR body** say what is true on this head.

## Runs

Your probes and mutants, and the author's mutants re-run: unique signal only. One `CARGO_TARGET_DIR` outside the checkout; one build at a time, `CARGO_BUILD_JOBS=3` for sweep. Do not run the slow sets whole, and dispatch no hosted run. Launch a run longer than ten minutes detached and poll it. Push probes to your own branch only.

## The report

Send it to the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 180 lines, then end your turn. **Never name your model**, in the report or a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict**: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings: each claim answered (held, falsified, could not tell); each MAJOR marked DEMONSTRATED or BY-INSPECTION; each finding's class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style lane sets, naming which of its questions you exercised;
- **spec deviations**, reported and not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against only read, and the wall-clock time taken.

Begin the first line with `HEAD ON ANY CARRIER REVIEW` and nothing else identifying.
