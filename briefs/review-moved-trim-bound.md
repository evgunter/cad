**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/refusal-text-is-not-cause.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.** Work alone: read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator. Your probe branch is `embed/moved-trim-bound-review-` followed by six random hex characters you generate now. Open no PR, comment on none.

## What you are reviewing

**PR 9890**, `embed/moved-trim-bound`, at the frozen head `b2657dcfcd1035848576e449a6948430d9ec0784`. Read `git diff origin/main...b2657dcfcd1035848576e449a6948430d9ec0784`. The kernel change is `StopError::of` and `StopError::derived` in `crates/topo/src/cell_region.rs`, and the band handed to `lift_boundary`.

Read the PR body; the tracker row it carries; `cell_region.rs` down to its tests; `edge_operand` and `read` with every arm they reach (`crates/geom-brep/src/within_band.rs`); `LocusCertificate::decided_miss` and what limb 2 decides (`crates/geom-brep/src/certify.rs`), `EdgeCurve::carried` there; `placement_band` and the point-in-face door it calls; `Reads::read_brackets` and `Interval::from_certified`; every caller of `lift_boundary`; and `[topology.tiers]` in `docs/DESIGN.md`.

**Terms.**
- ε is the tolerance (1e-9 m by default); the band is ε to 10ε. A reading *decides within* at ε or less, *past* at 10ε or more, and is in the *gap* between.
- A **stop** is a trim edge or a vertex of a face. A chart cell, or a set of points on the face's carrier, is placed inside or outside the face only where it clears every stop past that stop's error.
- A **stop's error** says how far the trim may lie from the face's carrier.
- The **support** of a certificate is the curve and surfaces it was decided on.

## What is at stake

**An error read too small places a point on the wrong side of a trim.** The readers clear two faces apart, or call a point of a face outside it, on that. It is a silent wrong verdict and a MAJOR; demonstrate it. An error read too large costs a cut or a refusal.

## Claims to falsify

The dispatcher's statement of what the unit asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **The reading gives the bound.** `Within` means every point of the carrier over the span lies within ε of the face's surface, for every member of the enclosures. Trace it for each carrier against each surface `edge_operand` takes. Is any arm a comparison of parameters, a sampled reading, or one against the whole double cone or an unbounded carrier?
2. **ε is what placement needs.** The certificate's bound and the derived one are both ε. A cell clears the stop when it is past that. Derive why a trim ε off the carrier cannot put a point more than ε outside it on the inside, at a plane, and at a cylinder whose radius is near ε. Does a sharp corner between two such edges need more?
3. **The vertices.** On a derived edge the ends' own distances stand in for `max_residual`. Is anything else folded into `max_residual` that a derived edge drops? A vertex no edge of the face reaches; a vertex two edges give different errors; a closed edge.
4. **Nothing undecided is read as decided.** The gap, a refusal, a non-finite bracket, a carrier the reader does not take, a vertex with no point. Each must end at the band.
5. **The parameters and the carrier are brackets of what is stored**, at `f64`, `Interval`, `Sym`, `Probe` and a dual. At a scalar whose bracket is wide, or whose value is opaque, what is read? Does a parameter range past the curve's domain, or reversed, read anything?
6. **The re-pinned row.** It pinned `Undecided` for a face lifted 0.3ε off its edges and now pins `Outside`. Is the new answer right by the geometry, and is a face swapped under its edges still caught where it should be?
7. **The map does not matter.** Try one that is no isometry (a scale, a shear, or an edge and a face moved apart by hand), a move a hundred million units out, and one whose rounding is close to ε.
8. **The gate `shares_content_by` is kept first.** Can the read and the derived answer differ on one body in a way that matters? Is there a body whose certificate is read (same values) where the derived reading would refuse?
9. **The dropped run** (`k_stats::detached`): the lift takes a decision and leaves it off the verdict log. Is the reason given at the site true, and is it what the rules ask (`crates/geom-core/README.md`)?
10. **The cost.** One reading per edge and face each time a boundary is lifted. Is it lifted once per window as claimed, for every caller? Measure a face of many ellipse trims.
11. **The rows can go red.** Re-run the author's five mutants by their definitions. Add your own: the derived bound returned in the gap; the vertices' distances dropped; one end's read for both; the whole double cone read; `params` swapped; the band's zero replaced by the bracket's own upper end.
12. **The docs, the tracker row, the README row and the PR body** say what is true on this head. The README is a design page: does its new text decide anything the old did not?

## Runs

Reviewer runs are unique signal only: your probes and mutants, and the author's mutants re-run. One `CARGO_TARGET_DIR` outside the checkout; `CARGO_BUILD_JOBS=3` for sweep; one build at a time. Do not run the slow sets whole, and dispatch no hosted run (CI is in busy mode). Launch a run longer than ten minutes detached and poll it. Push probes to your own branch only.

## The report

Send it to the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 180 lines, then end your turn. **Never name your model**, in the report or a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict**: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings: each claim answered (held, falsified, could not tell); each MAJOR marked DEMONSTRATED or BY-INSPECTION; each finding's class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style lane sets, naming which of its questions you exercised;
- **spec deviations**, reported and not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against only read, and the wall-clock time taken.

Begin the first line with `MOVED TRIM BOUND REVIEW` and nothing else identifying.
