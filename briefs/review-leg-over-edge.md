**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.** Work alone: read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator. Your probe branch is `embed/leg-over-edge-review-` followed by six random hex characters you generate now. Open no PR, comment on none.

## What you are reviewing

**PR 10052**, `embed/leg-over-edge`, at the frozen head `ce464fdff0137ff374734678440d31fd9e497770`. Read `git diff origin/main...ce464fdff0137ff374734678440d31fd9e497770`. The kernel change is in `crates/geom-brep/src/curve_pair/on_surface.rs` (`off_surface`, `round`, `stand`, `own_section`, `meet`, `place`, `Section::Circle`, `Reached`) and `crates/topo/src/region.rs` (`landings`, `Leg::placed`, `offer`).

Read the PR body; every tracker row it carries; `on_surface.rs` whole; `region.rs` whole: how a leg's landings are placed, counted, compared with one another and with the leg's start and end, and a side named from the nearest; `crates/topo/src/torus_region.rs`; `decide_reaching_signed` and `Unreached` in geom-core; `placement_band` and `StopError` in `crates/topo/src/cell_region.rs`; `[topology.tiers]` in `docs/DESIGN.md`; and PR 7301, where the direction table was ratified.

**Terms.**
- ε is the tolerance (1e-9 m by default); the band is ε to 10ε, or `(m/2, m)` where a station is placed at the trim's own error `m`.
- The **point door** says whether a station, a point of a face's carrier, lies in the face. It walks **legs**, curves on the carrier, and reads their crossings with the face's edges. A path it cannot read is **set aside**, and the next is tried.
- An edge may **stand off** its face's torus by up to ε. Its **foot** is its nearest point on the torus, and that is what bounds the face there.
- Some edges are read by **the plane they lie in**: the leg is cut by that plane, and a root is a point of the torus and the plane, not of the edge. Its **reach** is how far along the leg the foot's own crossing may be from it.

## What is at stake

**A station named on the wrong side**, in the door every placement on a torus asks: a silent wrong verdict on main as soon as it lands. Demonstrate it. The cost side: **a side read on main that no path reads now**, on a body the doors build, since then a valid body is refused.

## Claims to falsify

The dispatcher's statement of what the unit asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **`off_surface` bounds the distance** from every point of the edge's carrier to the torus or the spindle sheet: spiric, circle (parallel, meridian, both Villarceau circles), ellipse. Sample it: tilted, shifted and resized circles, a circle near none of the four, a horn, a spindle sheet with the minor radius the greater, a major radius read as negative. Is it a bound at `Interval` and at `f64`, rounding included?
2. **It stays at rounding for an edge at rounding**, a hundred metres from the origin too, and turned. If it is loose there, by what factor, and what does that set aside?
3. **The foot's crossing is within the reach.** "The edge lies in its plane, so its foot lies within `m` of the plane, and the leg meets the foot only where its own height is at most `m`": check it, then the arc's length against `m/√((d−m)(2A−d+m))`, at grazing depths above all.
4. **One crossing of the foot in each stretch, and none outside.** The author's argument goes by the plane; the count that matters is of the edge's foot. Attack it where the plane is near the figure-eight (offset near R − r): the section may be one loop where the edge's oval is one of two. A Villarceau circle where it crosses its mirror; a circle whose mirror is itself or nearly.
5. **`Section::Circle` by the nearer of the edge and its mirror**, and an oval by its side: with the reach added, is a root ever given to the wrong one, or dropped? "A parallel's plane is no parallel leg's to cross": is a parallel edge met by a meridian leg read right?
6. **`Grazes`.** A leg whose extreme is within the band of the plane is set aside, whatever `m` is. How many paths that main reads does that lose for edges at rounding, and is a station ever left with none?
7. **The ends** (`place`): the parameter's reading against the reach. Is `π·a/r` right for each carrier, about each centre? A closed edge with no ends; a span of a whole turn; the wrap; two edges that share a vertex, each of whose crossings is told past its own end, so that a leg slips between them.
8. **The reach along the leg** (`along_the_curve`, `Leg::placed`): every reader of a meeting's reach. Is an arc length anywhere read as a distance in space, or the reverse? Meetings that an end holds, and the refusal's `Windows` with none found.
9. **At the band the door is handed.** Sweep the two sides of an edge off its torus at (ε, 10ε) and at (m/2, m), stations from just past the band out, `f64` and `Interval`, planes from steep to grazing, all leg kinds. Count wrong sides on main and on this head.
10. **Nothing moves on bodies the doors build**: compare the two doors over their torus faces, near corners, seams and inner equators. The author found no side changed; count what is set aside.
11. **The table is untouched**, and the two rows filed on CPAIR's slate say what is true: that a meridian leg read the other way would be exact, and that a spline edge under a parallel leg by the crest has no such reach. If you can make the second name a wrong side on this head, that is a MAJOR on main and not on this PR: say so.
12. **Cost.** What a torus placement costs before and after, and whether the edge's stand is worked out again for every leg.
13. **The rows can go red.** Re-run the author's mutants by their definitions. Your own: the stand halved; the reach without the angle; the depth not lessened by `m`; the ends not cleared; the mirror's test without the reach; the turn's bound without `π`.
14. **The docs, the closed row and the PR body** say what is true on this head.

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

Begin the first line with `LEG OVER EDGE REVIEW` and nothing else identifying.
