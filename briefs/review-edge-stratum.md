**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/refusal-text-is-not-cause.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.** Work alone: read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator. Your probe branch is `embed/edge-stratum-review-` followed by six random hex characters you generate now. Open no PR, comment on none.

## What you are reviewing

**PR 9856**, `embed/rest-head-edge-any-carrier`, at the frozen head `75777d058d263371c1b6f1befcf00457d4569cdb`. Read `git diff origin/main...75777d058d263371c1b6f1befcf00457d4569cdb`. The kernel change is `farthest_from_edge` and `foot_near` in `crates/topo/src/clearance/part_distance.rs`. The rest is rows, a lens fixture moved out of a test file, and the tracker.

Read the PR body; the unit's row, whole: `work/embed/a-rests-head-stops-at-the-vertex-where-it-leaves-the-face-beside-an-ellipse-or-spline-edge.md`; and `docs/DESIGN.md` `[topology.tiers]`, where it says what an unshared edge owes past its leave. In the kernel: `piece_within`, `within_by_surface`, `Stretch`, `inside_span`, `rate_over`, the head's cutter and its stop reasons, `geom::Curve3::{nearest, param_near, ders1}`.

**Terms.**
- ε is the tolerance (1e-9 m by default); the band is ε to K·ε, K = 10. The **level** is K·ε + ε.
- An edge of one face that meets what two faces share is read outward from the shared vertex. The **head** is the stretch shown to stay within the level of the other face. The **rest** is what follows, and it must stand more than the band from that face.
- A head piece is within the level of the face by one of three **strata**: near a vertex of the face, near a boundary edge of it (this unit), or over its interior.
- The ask that reads heads and rests is not wired on main. It is on `embed/rest-ask-wired`.

## What is at stake

**A `true` that is wrong is a silent wrong verdict once the ask is wired**: the head runs on over a stretch that has left the face, nothing asks that stretch, and a body whose faces come within the band is certified. That is a MAJOR; demonstrate it with a piece and an edge, or a body. A `None` that need not be costs a cut, or a refusal of a valid body.

## Claims to falsify

The dispatcher's statement of what the unit asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **The inequality.** `|D(t)| ≤ max(|D(t₀)|, |D(t₁)|) + ½(t₁ − t₀)·sup|D′ − D′(t̄)|` for every `t` in the range. Derive it yourself. Then check that the code computes a bound of it: the rate of `e∘s`, the sign and order of `s₀` and `s₁`, the middle each rate is taken about, and what each enclosure covers.
2. **The rates' difference is an enclosure of the difference, not of something narrower.** `turns` subtracts the rate at `middle(t)` from the rate over the range, for each curve apart. `s` takes the middle of `[t₀, t₁]` to the middle of `[s₀, s₁]` only up to rounding, and `geom::mid_param` rounds too. Does the argument need them to be the same point? Follow the rounding through on a piece of 1e-12 and at a parameter near 1e4.
3. **`s` stays inside the span.** Both parameters are strictly inside `inside_span`. Are all of `s`'s values, and does the enclosure of `e` and `e′` over `(s₀.min(s₁), s₀.max(s₁))` cover every point the argument uses? Attack with wide end brackets (`Interval` bodies), a span the brackets nearly fill, `s₀ = s₁`, and a span that passes a circle's or an ellipse's stored turn.
4. **The point of the edge is a point of the face.** The stratum bounds the distance to the *edge's curve*. The claim used by the caller is about the *face*. What stands between them, and is it paid for anywhere in `level`?
5. **The feet owe nothing.** Any result of `foot_near` gives a sound bound or `None`: a far branch, a stationary point, the wrong side of a seam, `NaN`, an infinite step, a foot at the span's end. Does any consumer read one as a foot?
6. **The early `None` past `level` changes no answer**, at either caller in `piece_within` (the second takes a minimum over middles).
7. **On a closed edge** a stretch at the seam is the vertex's, and a stretch beside it is read. Try a whole ellipse, a whole circle, and a closed spline whose seed takes the far side.
8. **It loses nothing it replaced.** The line's and the circle's closed forms and `PAST_A_HALF_TURN` are gone. Find a piece beside a line or an arc that they read `true` and this reads `None` at the cutter's floor. Arcs past a half turn, a piece crossing over its edge, a piece at a steep angle, one far from the origin.
9. **The lens clears for the reason given.** The head's last piece before the leave is within the level by this stratum, on the ellipse. The leave of 4.52518e-4 is a closed form that shares nothing with the kernel. Merge the head into a scratch copy of `embed/rest-ask-wired` (never pushed), and check that the pair that branch refused in `topo::all` `a_sliver_whose_wall_closes_a_lens_at_one_vertex` now passes the rest ask: the author did not try it.
10. **The rows can go red.** Re-run the author's five mutants by their definitions. Add your own: the middle's rate left out on one of the two curves; the factor ½ made ¼; `slope` with its sign flipped; the enclosure of `e′` taken at the middle; the ends' distances read with `lo`. Report the red rows by name.
11. **The sampled rows' oracles share nothing with the reading**, and they would see a head that ran 1% too long.
12. **The docs, the row and the PR body** say what is true on this head. The cost on the necks is stated: is it all of it, at a face with hundreds of edges?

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

Begin the first line with `EDGE STRATUM REVIEW` and nothing else identifying.
