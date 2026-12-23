**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.** Work alone: read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator. Your probe branch is `embed/cone-door-two-rulings-review-` followed by six random hex characters you generate now. Open no PR, comment on none.

## What you are reviewing

**PR 10050**, `embed/cone-door-two-rulings`, at the frozen head `b602e7f00bb6b4baeafebebb723c872e650ab658`. Read `git diff origin/main...b602e7f00bb6b4baeafebebb723c872e650ab658`. The kernel change is `stands_beside` and `one_side_along` in `crates/topo/src/region.rs`, asked first by `landings`.

Read the PR body; every tracker row it carries; `region.rs` whole: how a path's legs are chosen, `landings`, `offer`, `off_leg`, `Leg::place`, how crossings are counted, the nearest taken and a side named from it; the ruled region's legs (`crates/topo/src/ruled_region.rs`), its apex and its open ends; every other surface whose region offers a leg that is a line; `on_surface.rs`'s direction table (`crates/geom-brep/src/curve_pair/`); `placement_band` in `crates/topo/src/cell_region.rs`, for the bands the door is handed; `k_stats::detached` and `splice`; and `[topology.tiers]` in `docs/DESIGN.md`.

**Terms.**
- ε is the tolerance (1e-9 m by default); the band is ε to 10ε, or `(m/2, m)` where a station is placed at the trim's own error `m`.
- The **point door** says whether a station, a point of a face's carrier, lies in the face: it walks a **path** of one or more **legs**, curves on the carrier, and reads the path's crossings with the face's edges. A path it cannot read is **set aside**, and the next is tried.
- A **ruling leg** runs along a cone's or a cylinder's ruling. Its **plane** holds it and the surface's normal there.
- An edge **beside** a leg stands past the band on one side of that plane, all along the leg.

## What is at stake

**A crossing taken for none** changes the count, so the station is named on the wrong side: a silent wrong verdict in the door every placement on a cone or a cylinder asks, on main as soon as it lands. That is a MAJOR; demonstrate it. A pair wrongly left to the old reading costs only what main costs today.

## Claims to falsify

The dispatcher's statement of what the unit asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **The geometry.** Both the offset and the place are affine along a line edge, so the stretch with a place from a band before the leg's start to a band past its end is one piece, and its offset is extreme at that piece's ends. Is the edge as read here (its carrier between its parameters) the edge the rest of the door reads, the chord between its vertices?
2. **What is asked is enough.** No crossing of the leg with the edge, or with the edge moved by its error, is missed. Try an edge whose crossing is just past a corner, just before the start, and at an end of the edge itself; and a leg that slips through the gap between two edges at a vertex, each of them beside it.
3. **An open end** (the apex): the leg runs on to it. What is the stretch there, and is a pair ever answered that meets at or near the apex?
4. **The clamps.** An edge square to the leg divides by zero. Go through `cut`, its `min` and `max` and the clamp to 0 and 1, for an infinity, a NaN and a wide enclosure, at `f64`, `Interval`, `Sym` and the probe, both orders of the edge, both signs. Is each outcome a true reading of the stretch or undecided?
5. **An edge off the leg altogether**: its nearer end is read, and the answer is no landing either way.
6. **The band.** At `(m/2, m)`, is past `m` enough, when `m` is this edge's error, a neighbour's, or a vertex's? Is the plane's own normal, or the leg's start, off by more than that a metre away?
7. **Nothing answered before changes side, and nothing answered is refused.** Compare the two doors over cone and cylinder faces: many stations, near rulings, corners, seams and apexes, faces reflex at a vertex, holes. The author's sample finds none.
8. **Which paths name the side on the witness**, `4v3` and `6v3` against `6v5` of the two tipped cones: is it right by the geometry there, read independently of the door?
9. **Who else reads it.** `landings` serves every carrier. Which other pairs of a line leg and a line edge reach it now, and is the claim true there?
10. **The log.** An undecided pair leaves nothing, and an answered one leaves two margins. Is what is dropped a decision anything downstream relied on, and does the predicate's row still say what is measured?
11. **The pinned count that moves**, 33 to 44 in `a_cones_circle_legs_read_no_chart_frame_at_the_escalation`: read what that row was made to hold, and say whether more frames now disagree about a station than did. **The rows can go red.** Re-run the author's mutants by their definitions. Your own: one end of the stretch alone; the band before the start left out; the offsets' signs compared without the band; the leg's end taken as its start; the stretch read of the far half of the edge.
12. **The docs, the closed row and the PR body** say what is true on this head: that the apex is not decided, what the cylinder gains, and that the body of the two tipped cones is still refused for another cause.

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

Begin the first line with `CONE DOOR REVIEW` and nothing else identifying.
