**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.** Work alone: read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator. Your probe branch is `embed/trim-error-without-locus-review-` followed by six random hex characters you generate now. Open no PR, comment on none.

## What you are reviewing

**PR 9992**, `embed/trim-error-without-locus`, at the frozen head `fcc2c54aee391347e6efec7628d85ba0acbc5064`. Read `git diff origin/main...fcc2c54aee391347e6efec7628d85ba0acbc5064`. The kernel change is `EdgeErrors::of` in `crates/topo/src/cell_region.rs`: a few lines, on which much rests.

Read the PR body; every tracker row it carries; `EdgeErrors` whole, `derived` above all, with `ArcErrors`, `lift_boundary` and `placement_band`; `geom_brep::edge_operand`, what it reads down to `carrier_distance`, and `distance_within`; `LocusCertificate::reads` and where a certificate's support is recorded; `EdgeCurve::carrier` and `stored_carrier`; every reader of a stop's error in `cell_region.rs` and `crates/topo/src/clearance/`; how a face's edge is certified against that face for each description (`crates/geom-brep/src/certify.rs`); and `[topology.tiers]` in `docs/DESIGN.md`.

**Terms.**
- ε is the tolerance (1e-9 m by default); the band is ε to 10ε.
- A **stop** is an edge or a vertex of a face's trim. Its **error** bounds how far it lies from the face's carrier; a set of points is told from the stop only past it. A stop with none is told at 10ε.
- A **locus certificate** is what an edge described as the crossing of two analytic surfaces keeps from its finish. Its **support** is the carrier, the parameters and the two surfaces it was shown for.
- An error is **read** off that certificate, or **derived** again on the edge and the face as they are stored.

## What is at stake

**An error smaller than the true distance** lets a cell or a foot be placed on the wrong side of a trim: a silent wrong verdict, so a MAJOR; demonstrate it. This ships: every edge with no certificate changes from 10ε to about ε, for `cell_region` and for heads and rests alike. An error too large costs a refusal or a cut.

## Claims to falsify

The dispatcher's statement of what the unit asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **The derived error is at least the edge's true greatest distance from the face's carrier**, over the edge's whole span, for every description and every carrier an edge can have, a fitted spline and a spiric among them. Look for a kind the author's table does not hold: an ellipse on a cone or a torus, a helix or a spline on a sphere, an edge whose span wraps, a short span of a long carrier.
2. **A bound within the reading's zero is a distance**, on both sides of a curved face and near a singular point: a cone's apex, a sphere's pole, a torus's inner equator, an edge that runs through one.
3. **Where the reading does not certify, the stop is at the band**, and nothing in between is given. A reading in the gap, a fault, an unbounded bracket, a NaN.
4. **The reading is about the carrier, and the trim is the edge.** Does an edge with no locus certificate hold its carrier any looser than one with (a tangent edge, an edge on one record of two faces, an edge a spline face shares)? What else that a certificate vouches for is no longer vouched for, and does any reader need it?
5. **The ends.** A vertex's error for an edge with no certificate is measured. Is it at least the vertex's distance from the face, and does a neighbouring edge's stop still cover the gap between the two?
6. **The gate asks for the stored carrier now.** Is the certificate's support always the stored one, on every path that builds, moves, splits or reverses an edge? Can the wider match pass a certificate that is not about this span, or that is stale? Is any other reader of a certificate asking by the clamped view?
7. **Every scalar.** The same at `Interval`, at `Sym` and at the probe, moved and at rest.
8. **Shipped verdicts.** Find a cell whose answer moved beside an edge with no certificate, and check the new one against the geometry: a fillet's junction edge, a wall shared with a spline, a seam's neighbour. Is there one that is now wrong?
9. **Cost.** By body: which edges are derived now that were not, and what do they cost? A spline edge with no certificate on a sphere or a torus is said to cost 0.24 s a lift, and none was met. Find one a user would build.
10. **The rows can go red.** Re-run the author's four mutants by their definitions. Your own: the derived error halved; the miss read at the span's ends alone; the lesser of two faces' errors taken; the face's surface as it was before the move; the measured end distances read from below.
11. **The docs, the three tracker rows and the PR body** say what is true on this head, the cost and the remaining refusal of the tilted elbow among them.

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

Begin the first line with `TRIM ERROR REVIEW` and nothing else identifying.
