**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/refusal-text-is-not-cause.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.** Work alone: read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator. Your probe branch is `embed/near-region-singular-charts-review-` followed by six random hex characters you generate now. Open no PR, comment on none.

## What you are reviewing

**PR 9896**, `embed/near-region-singular-charts`, at the frozen head `f31b5c223c36d90f0c034d85780bf909684edd86`. Read `git diff origin/main...f31b5c223c36d90f0c034d85780bf909684edd86`. The kernel change is `cuts_in_one_piece`, `placement_band` and `near_region_lifted` in `crates/topo/src/cell_region.rs`, and `piece_off_plane` and `foot_station` in `crates/topo/src/clearance/part_distance.rs`.

Read the PR body; every tracker row it carries; `cell_region.rs` down to its tests, `Near`'s premise first; `within_by_surface` and `within_band_from` in `part_distance.rs`; the point-in-face doors a station or a cell's centre is given to (`contfp`, `curved_face_placement`, `crates/topo/src/contain.rs`), and in them every decision about a cone's apex and nappe, a sphere's pole and a torus's axis; `carrier_distance::reach` (`crates/geom-brep/src/curve_face/carrier_distance.rs`); `chart_singularity::singular_points`; every caller of `placement_band` and of `near_region_lifted`; and `[topology.tiers]` in `docs/DESIGN.md`.

**Terms.**
- ε is the tolerance (1e-9 m by default); the band is ε to 10ε.
- A **set about a piece** is every point of a face's carrier within a *reach* of some point of the piece, a stretch of an edge or one point.
- The set is **placed** in two steps: it is shown clear of every trim edge and vertex, and one *station* of it is placed by the point-in-face door. That speaks for the whole set only if the set is connected.
- A **nappe** is one of a cone's two halves.
- A **certified error** says how far a trim edge may lie from the face's carrier; a face with none is placed at the whole band.

## What is at stake

**A set placed inside that has a point outside the face** lets a head run past where the edge leaves the band, and the clearance engine reads two faces as resting where they are apart or cross. A cell placed wrongly is a wrong verdict on main today, since `placement_band` ships. Either is a silent wrong verdict and a MAJOR; demonstrate it. A set left undecided costs a cut or a refusal.

## Claims to falsify

The dispatcher's statement of what the unit asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **The cone's cut is one piece.** Derive it. Then attack it: a centre on the axis; a centre inside the cone and outside; half-angles near 0 and near a right angle; a centre on the far nappe's side of a face on this nappe; a ball just clear of the apex plane; a ball tangent to the nappe.
2. **The cuts join up.** Each ball's cut is connected, and the cuts vary continuously along the piece, so the whole set is connected. Is that so where the cut changes from a disc to a belt, and where a ball only touches the carrier?
3. **`piece_off_plane` is a bound from below for the whole piece**, for every member of the enclosures, on every carrier a piece can have, a closed circle and a spline over a crease among them.
4. **The quarter-reach test is enough on a sphere and a ring torus.** The author reports that every ball cuts either in one piece whatever its radius, so that the test guards no verdict there. Is that true of a ring torus? A ball about a point on the axis, or one wide enough to meet both sides of the hole?
5. **`placement_band` on the three carriers.** Its argument for the narrower band was written for charts with no singular point. Go through each door's decisions: which read a singular point, and does each fall the same way at the narrower band? The author names the cone's (which nappe a point is on, whether it is the apex) as the one to press. Is it true that *both* callers clear the apex at the full band first?
6. **Shipped verdicts.** Find a sphere, torus or cone cell whose answer moved, and check the new one against the geometry. Cells on a pole, across the seam, at a torus's inner equator, near an apex.
7. **`foot_station` near a pole** answers a place, and nothing is owed it. Is each reader's use of it so? What of a foot at the pole itself, a point on the axis inside the sphere, and the centre?
8. **What stays undecided.** A spindle sheet, a spline with a collapsed side, a horn torus: does each still stand down at every door that needs it?
9. **The rows can go red.** Re-run the author's seven mutants by their definitions. Add your own: the apex plane's distance read from above; the band's top left out of that clearance; the piece's middle alone read; the nappe not checked at the station; the trim's error halved; the reach not taken off one stop kind.
10. **The sampled check** can see a wrong placement. How near the trim do its sets reach, does it hold a cone's belt, a pole inside a set and a set across a seam, and what does it draw nothing of?
11. **The docs, the tracker rows, the README row and the PR body** say what is true on this head. The README is a design page: does its new text decide anything the old did not? Is each of the three filed P1 rows right about its cause?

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

Begin the first line with `SURFACE STRATUM REVIEW` and nothing else identifying.
