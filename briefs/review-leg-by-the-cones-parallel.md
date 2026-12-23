**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.** Work alone: read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator. Your probe branch is `embed/leg-by-the-cones-parallel-review-` followed by six random hex characters you generate now. Open no PR, comment on none.

## What you are reviewing

**PR 10170**, `embed/leg-by-the-cones-parallel`, at the frozen head `a0bff925dabb67b1a4a0f21106e21150e2ddd91a`. It is stacked on PR 10152 (`embed/leg-by-the-crest` at `e50383d0a6e9cb33872830b287c6605623ae4da6`): its own change is `git diff e50383d0a6 $(git merge-tree --write-tree e50383d0a6 a0bff925dabb67b1a4a0f21106e21150e2ddd91a | head -1)`, thirteen files. The kernel change is in `crates/geom-brep/src/curve_pair/on_surface.rs` (`Leaning`, `SurfaceCurve::square`, `left`, `Section::Nappe`, `LEVEL`, `meet`), with its readers in `crates/topo/src/region.rs`, `ruled_region.rs` and `sphere_region.rs`.

Read the PR body; every tracker row it carries; `on_surface.rs` whole; `region.rs`, `ruled_region.rs` and `sphere_region.rs` whole: how a leg's landings are placed, counted, compared with one another and with the leg's start and end, and a side named from the nearest; `co_surface` and the crossing reading it calls, for a sphere and a plane; `placement_band` and `StopError` in `crates/topo/src/cell_region.rs`; `[topology.tiers]` in `docs/DESIGN.md`; and PR 7301, where the direction table was ratified. The unit below this one gave a torus's parallel its square surface, and has its own review: here the torus is in question only where this diff moves it.

**Terms.**
- eps is the tolerance (1e-9 m by default); the band is eps to 10 eps, or `(m/2, m)` where a station is placed at the trim's own error `m`.
- The **point door** says whether a station, a point of a face's carrier, lies in the face. It walks **legs**, curves on the carrier, and reads their crossings with the face's edges. A path it cannot read is **set aside**, and the next is tried.
- An edge may **stand off** its face's surface by up to its error. Its **foot** is its nearest point on the surface, and that is what bounds the face there.
- A leg along a cone's **parallel** (its circle about the axis) or a sphere's **small circle** lies in a plane that does not hold the surface's normals, so an edge off the surface crosses that plane away from where its foot crosses the leg.
- The **square surface** holds those normals, to second order: here a sphere about the cone's apex or the point where the small circle's tangent cone closes. Where the normals lie within 1 in 8 of the leg's plane, the plane is kept, and what it leaves is added to the meeting's **reach**: how far along the leg the foot's own crossing may be.

## What is at stake

**A station named on the wrong side**, in the door that every placement on a cone or a sphere asks: a silent wrong verdict on main as soon as it lands. Demonstrate it. The cost side: **a side read on main that no path reads now**, on a body the doors build, since then a valid body is refused.

## Claims to falsify

The dispatcher's statement of what the unit asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **The geometry.** The sphere through the parallel about the cone's apex is square to the cone, whatever the half-angle; the one for a small circle is square to the sphere; each leaves the normals by `m^2/2P`. Check with signs: both nappes, a reversed or turned chart, a pole at either end, half-angles from 0.01 to 1.56 rad, a circle closing on its pole and one near a great circle, a hundred metres from the origin.
2. **What the plane leaves is `m*|rise/run|`, and the reach holds it.** Along the leg it is that over the tangent of the angle at which edge and leg cross. Is that angle in the reach? Take an edge nearly along the leg, one that touches it, and `m` at the top of its band and at a trim's error far past eps.
3. **Where `m` comes from.** The share is of the edge's stand off the surface: is it bounded for a circle, an ellipse and a spline, and what holds where nothing certifies it?
4. **The other nappe.** The sphere about the apex cuts a cone in two parallels; `Section::Nappe` tells them apart. A station, an edge or a leg near the apex; an edge that crosses the apex; the choice where the enclosure is loose.
5. **The hand-over at 1 in 8.** Is each arm right where the choice is not proved, at `Interval` above all? Is any station lost at the border that both arms read a little way from it?
6. **Size.** Faces of 20 m and 200 m, edges to a kilometre from the apex. The author says that nothing is lost for a circle or an ellipse, and that on a 200 m cone 25 of 712 stations on spline edges are no longer read, none wrong. Is it so, and does a body of ordinary size meet that?
7. **The far edge.** A sphere is met by an edge at places the plane was not: a crossing on the far side of the face, or one far along the edge, read as the leg's.
8. **Every reader of the crossing's side.** `offer` takes the sign of the edge's side of the surface as the side of the leg: is that so for a sphere, whose normal turns along the edge, at both ends of the bracket, and for an edge that touches the leg and turns back?
9. **The order in which paths are tried** at the cone's door: rulings, then parallels. Does it change which path answers where two that both read would disagree?
10. **What does not move.** A cylinder's parallel, a meridian, a ruling, a great circle and a plane's line read as before. A torus's parallel keeps the arms of the unit below; the shared code has one home and no second copy.
11. **PR 9992 places stations at the band `(m/2, m)`** (`embed/trim-error-without-locus`). Run strips at that band with both merged: right, wrong and undecided, on main, on this head and on the two together.
12. **Nothing moves on bodies the doors build**: compare the two doors over their cone and sphere faces, near corners, seams, poles and apexes. Count what is set aside.
13. **Cost** of a placement before and after, for circles, ellipses and splines, at both scalars, and of one whole body.
14. **The rows can go red.** Re-run the author's mutants by their definitions. Your own: the plane everywhere with no share; the share halved; the share with no angle; the nappe dropped or turned; the border at 1 and at 64.
15. **The docs, the tracker rows and the PR body** say what is true on this head.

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

Begin the first line with `CONE PARALLEL REVIEW` and nothing else identifying.
