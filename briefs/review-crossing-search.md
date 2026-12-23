**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/refusal-text-is-not-cause.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.** Work alone: read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator. Your probe branch is `embed/crossing-search-review-` followed by six random hex characters you generate now. Open no PR, comment on none.

## What you are reviewing

**PR 9857**, `embed/crossing-search-ends`, at the frozen head `4555292f9824f9d27aeadfc9c8d914fd7cfeed75`. Read `git diff origin/main...4555292f9824f9d27aeadfc9c8d914fd7cfeed75`. The kernel change is in `crates/topo/src/injective.rs`: `where_it_meets`, `met_from`, `over_segment` and their one caller, `passes`. The rows are `injective/crossing_search_rows.rs`.

Read the PR body; both rows it closes and the one it files; `docs/DESIGN.md` `[topology.tiers]`; and in the kernel `shown_to_cross`, `passes` and what it does with the interval, `Psi::value`, `Psi::rate`, `rect_jet`, `meet`, `shared_part`, and `k_stats`' decision log.

**Terms.**
- ε is the tolerance (1e-9 m by default); the band is ε to 10ε, where nothing is decided.
- The *embedding question* asks whether a body's faces meet only on what they share. It ends `Embedded`, or tells a crossing, or refuses.
- A *path* is a straight segment in one face's chart. `psi` is the signed distance from the other face's carrier. A piece of the path is *decided* where `psi` over it is past the band on one side.
- A *family* is a body at an interval scalar: the enclosure of many members.

## What is at stake

The interval returned must hold **every** parameter at which the path can meet the carrier, at every member. `passes` reads the surface over that interval and tells a crossing from it. **An interval too small tells a crossing that is not there**: a wrong verdict, and a MAJOR; demonstrate it. One too large costs a told crossing, which then refuses. A search that does not end is the defect this repairs.

## Claims to falsify

The dispatcher's statement of what the unit asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **The interval is a superset, wherever each descent stops**: decided off, kept whole, out of parameters, out of readings. Take `ahead` as it stands when the loop ends for each reason, at both ends. Is the piece popped last ever lost?
2. **`low <= high` is safe to drop on.** "Ends that pass each other leave nothing that can meet." Each descent decides its own pieces, at its own cuts. Can the two disagree about a parameter, and is the empty answer then right?
3. **`over_segment` encloses `psi` over the segment, for every member.** The mean value theorem along a segment of the chart, with the rate over the whole box. Is `velocity` the derivative along the segment in the parameter `[0, 1]`; is `Psi::rate` over `enc` a bound at every point of the segment on every carrier kind and graph arm; is `rect_jet` an enclosure at a pole, an apex and a spline's knot? A rate that is not a number, or `None`, must leave the box's reading.
4. **The meet never panics and never narrows wrongly.** `meet` asserts in a debug build where its two parts are disjoint. Both contain the true value, up to what rounding? Attack a segment of 1e-15, one far from the origin, one at a kink of a piecewise `psi`.
5. **The family stop's argument.** "Every piece holding that parameter is undecided and wider than the band" needs `value` to be inclusion-monotone. Is it, now that a piece's value is a meet, and its rate is read over a box that shrinks with the piece? If it is not, what does the stop lose: the superset, or only tightness?
6. **The stop does not fire early on a value that would have narrowed.** At one body, not a family, the far parameter's value is a point's enclosure, normally far under the band. When is it not? The factor two: how much wider can the interval be than main's, and does any told crossing on main become a refusal?
7. **The bound is what the doc says**: at most `2·END_READINGS` pieces, "each decided once, and one parameter beside each". Count them. Is the log's growth bounded by it, and how many searches does one ask make?
8. **No verdict moves but the runaways.** The author compared search by search on the rows it ran. Find a body where a crossing main tells is now refused, or the reverse. The five wider intervals in `self_intersection_proves_injectivity` were not sized: size them.
9. **`Err(())` and `Ok(None)` mean what they did** to `passes`: a value that does not certify, on a piece main would not have read at all, or the reverse.
10. **The rows can go red.** Re-run the author's nine mutants by their definitions in the row file. Add your own: the end returned on a kept piece is its far side; the exhausted search answers `None`; the rate read at the segment's middle; `from` read at `b` with the rate unreversed; `low <= high` made `low < high`. Report the red rows by name.
11. **The body rows** abort on main and end here for the reason given, and their bound is a count of work that would grow if the search ran away again.
12. **The docs, both closed rows and the PR body** say what is true on this head.

## Runs

Reviewer runs are unique signal only: your probes and mutants, and the author's mutants re-run. One `CARGO_TARGET_DIR` outside the checkout; `CARGO_BUILD_JOBS=3` for sweep; one build at a time. Do not run the slow sets whole. Launch a run longer than ten minutes detached and poll it. Hosted CI is read by the orchestrator. Push probes to your own branch only.

## The report

Send it to the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 180 lines, then end your turn. **Never name your model**, in the report or a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict**: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings: each claim answered (held, falsified, could not tell); each MAJOR marked DEMONSTRATED or BY-INSPECTION; each finding's class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style lane sets, naming which of its questions you exercised;
- **spec deviations**, reported and not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against only read, and the wall-clock time taken.

Begin the first line with `CROSSING SEARCH REVIEW` and nothing else identifying.
