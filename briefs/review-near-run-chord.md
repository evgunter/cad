**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/refusal-text-is-not-cause.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.** Work alone: read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator. Your probe branch is `embed/near-run-chord-review-` followed by six random hex characters you generate now. Open no PR, comment on none.

## What you are reviewing

**PR 9867**, `embed/near-run-chord`, at the frozen head `8247e7c7795b1e998f222e926e5332726699b0c7`. Read `git diff origin/main...8247e7c7795b1e998f222e926e5332726699b0c7`. The kernel change is `runs_along` and `Chord::curved` in `crates/geom-brep/src/extent/near_run.rs`. The rest is rows, a fuzz and the tracker.

Read the PR body; both tracker rows it carries; the whole of `near_run.rs` down to its tests; `Cover::{range_along, range_about}` (`crates/geom/src/cover.rs`); `SpanLocate::enclosure_hull`; `structure_positive` and what it reads of a decoration; `Curve3::deriv` at an interval parameter, on every carrier; `UnitVec3::chord`; and every caller of `NearRun::of`.

**Terms.**
- ε is the tolerance (1e-9 m by default); the band is ε to 10ε.
- A **near run** gives a certified lower bound (the *low end*) on the distance from a stretch of an edge to other edges and vertices. It halves pieces until the bound is good enough or it gives up.
- A curved **piece** is read as a segment and a **bulge**: every point of the piece must lie within the bulge of the segment.
- A **member** is one body or parameter among those an enclosure holds.

## What is at stake

**A segment that leaves out part of the piece makes the low end too high**: a wrong answer that says two things are apart when they are near. The readers certify a body's faces apart with it, so that is a silent wrong verdict and a MAJOR; demonstrate it. A low end too small costs a cut or a refusal.

## Claims to falsify

The dispatcher's statement of what the unit asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **The argument.** If the derivative along the chord's direction is positive over the whole piece, each point's foot on the chord's line lies between the ends' feet, and the point is within `bulge` of the segment between the ends. Derive it. Then: is `bulge` still the right number for the chord not run on? It is read about the line through `p` along `dir`; the segment is `p..q`.
2. **For every member at once.** The ends, the direction and the derivative are enclosures. The claim is that one certified sign serves each member's piece along that member's own chord. Attack it with ends as wide boxes, ends whose boxes overlap, a carrier whose own data is wide, and a direction whose enclosure is wide or is no direction.
3. **`Curve3::deriv` at a hull encloses the derivative at every parameter in it**, on every carrier: a line, a circle, an ellipse, a spiric, a rational spline over interior knots and over a crease, a clamped spline at its end, a `Periodic` run past its base turn, back, or across its seam. A parameter range past the curve's domain.
4. **`structure_positive` is enough.** The author relies on this: it reads a clamped (`Trv`) bracket too, and that is safe because the true rate lies in the domain of every operation that computes it. That reason is not written at the site. Is it true for every arm of `deriv`, and where should it be written? Construct a bracket that is positive and does not hold the rate, if one can be.
5. **At a point scalar nothing moves.** The hull of two parameters is poison, so the old run-on stands. Is that so at every scalar that is not `Interval` (`f64`, the symbolic ones, a probe)? Does any caller that ships read at one? Does the same body now read differently at two scalars, and does anything rely on their agreeing?
6. **The old run-on is still sound where it is used**, and nothing else read the segment as holding the cover's whole range: the split of a piece into halves, `least_norm`, the step that picks which piece to cut, the ends' distance to a vertex.
7. **No low end falls.** The new segment lies inside the old one, so every low end is at least what it was, up to rounding. Find one that is lower.
8. **The cost.** One derivative over a hull for each curved piece. On a spline of many knots that is not free. Measure a run's time per piece before and after, on an ellipse and on splines of 5 and 60 control points.
9. **The turning-back row and the fuzz can go red.** Re-run the author's four mutants by their definitions. Add your own: the sign read at the middle; `dir` replaced by the tangent at `t0`; the direction negated; the hull taken of the ends' middles; `bulge` read about the run-on line's far end; the early return placed before the cover is read. Report the red rows by name.
10. **The fuzz's slack** (`1e-12 · size`) hides nothing: a hundred units out it is 1.7e-10. Would a real defect of that size matter to a reader at ε = 1e-12?
11. **The docs, both rows and the PR body** say what is true on this head: the defect's numbers, what is parted and how far out.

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

Begin the first line with `NEAR RUN CHORD REVIEW` and nothing else identifying.
