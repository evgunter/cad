**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.** Work alone: read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator. Your probe branch is `embed/leg-by-the-crest-review-` followed by six random hex characters you generate now. Open no PR, comment on none.

## What you are reviewing

**PR 10152**, `embed/leg-by-the-crest`, at the frozen head `e50383d0a6e9cb33872830b287c6605623ae4da6`. Its base is main at `5c9d84333327`, which holds PR 10052: read `git diff 5c9d84333327c01c6dbaba8e4a61cc7ff30e48c2...e50383d0a6e9cb33872830b287c6605623ae4da6`. The kernel change is in `crates/geom-brep/src/curve_pair/on_surface.rs` (`SurfaceCurve::square`, `Section::Square`, `section_side_as`, `meet`), with its reader in `crates/topo/src/region.rs` (`landings`, `offer`).

Read the PR body; every tracker row it carries; `on_surface.rs` whole; `region.rs` whole: how a leg's landings are placed, counted, compared with one another and with the leg's start and end, and a side named from the nearest; `crates/topo/src/torus_region.rs`; `co_surface` and the crossing reading it calls, for a sphere, a cone and a plane; `placement_band` and `StopError` in `crates/topo/src/cell_region.rs`; `[topology.tiers]` in `docs/DESIGN.md`; and PR 7301, where the direction table was ratified.

**Terms.**
- eps is the tolerance (1e-9 m by default); the band is eps to 10 eps, or `(m/2, m)` where a station is placed at the trim's own error `m`.
- The **point door** says whether a station, a point of a face's carrier, lies in the face. It walks **legs**, curves on the carrier, and reads their crossings with the face's edges. A path it cannot read is **set aside**, and the next is tried.
- A torus's **parallel** is its circle about the axis; the **crests** are its top and bottom ones, the **equators** its outer and inner ones. The parallel's own plane is tangent to the torus along a crest.
- A spline edge may **stand off** its face's torus by up to its certified error. Its **foot** is its nearest point on the torus, and that is what bounds the face there.
- The **square surface**: a surface that holds the torus's normals along the parallel, so that an edge meets it where the edge's foot meets the parallel. By the crests it is a coaxial sphere, by the equators a cone, and within 8 bands of an equator the parallel's own plane.

## What is at stake

**A station named on the wrong side**, in the door that every placement on a torus asks: a silent wrong verdict on main as soon as it lands. Demonstrate it. The cost side: **a side read on main that no path reads now**, on a body the doors build, since then a valid body is refused.

## Claims to falsify

The dispatcher's statement of what the unit asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **The geometry.** The sphere of radius `rho/|sin v|` about the stated centre is square to the torus along the parallel and leaves the normals by `m^2/2P`; the cone holds them exactly; the plane near an equator is `m*|sin v|` off. Check each with its signs: both crests, both sides of the tube, a spindle sheet inside and outside its apexes, a horn, a parallel whose radius closes on zero, a chart reversed or turned and a hundred metres from the origin.
2. **"Neither remainder is a length the band can read."** Take it at the largest stand the door admits (`m` at the top of its band, and the trim's error where it is far past eps), on tori from 1 mm to 200 m, slender and fat. Where is the product largest?
3. **The square surface's other curves are never the leg's.** The sphere meets the tube in two parallels and the cone in four; `Section::Square`'s `toward` and `nappe` tell which a root is on. Is a root ever given to the wrong one, or dropped: near where the two merge, past an equator, on a spindle sheet, for an edge that crosses both?
4. **The hand-over.** At `|sin v| = |cos v|` and at the 8 bands from an equator, a choice is made from an enclosure (`prove`) and one that is not proved falls to the sphere. Is each arm right where the choice is not proved, at `Interval` with a loose angle above all? Is `NoSquare` reached by a body?
5. **The window near an equator.** The author says that a parallel leg some `sqrt(band)` from an equator gives no reading and that other paths place every station. Find a face where they do not: a thin strip along an equator, a face with a hole there, a spindle sheet, a face whose only free paths are parallels. Compare with main, station by station.
6. **The far edge.** A sphere or a cone is met by a spline edge at places the plane was not. Is a crossing far along the edge, or on the far side of the torus, ever read as the leg's? Is the crossing reading's own box (`co_surface`) large enough on a torus of 200 m?
7. **Every reader of the crossing's side.** `offer` takes the sign of the edge's side of the surface as the side of the leg. Is that so for a sphere and a cone, whose normal turns along the edge, and at both ends of the bracket? An edge tangent to the leg; one that touches it and turns back.
8. **Nothing but a torus's parallel moves.** Every other family still reads its plane with the same verdict, a cone's and a sphere's parallels included (another unit has those: the row it files says what is wrong there).
9. **PR 9992 places stations at the band `(m/2, m)`** and lands on top of this. Run the author's strip, and strips of your own, at that band with both merged (`embed/trim-error-without-locus`): count right, wrong and undecided, on main, on this head and on the two together.
10. **Nothing moves on bodies the doors build**: compare the two doors over their torus faces, near corners, seams and equators. Count what is set aside.
11. **Cost** of a placement on a torus before and after, with edges that are splines and edges that are not.
12. **The rows can go red.** Re-run the author's mutants by their definitions. Your own: the plane everywhere; the sphere everywhere; the cone everywhere; the hand-over at the wrong angle; the nappe dropped; `toward` turned; the 8 bands at 0 and at 800.
13. **The docs, the tracker rows and the PR body** say what is true on this head: the module's transversality rule above all, which now has an exception.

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

Begin the first line with `LEG BY THE CREST REVIEW` and nothing else identifying.
