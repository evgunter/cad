# Unit: a parallel leg by the crest and a spline edge off its torus

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). **Branch:** `embed/leg-by-the-crest`, from `embed/leg-over-edge` (PR 10052, whose fix pass is running: `briefs/fix-leg-over-edge.md`). Merge its head in when I name it. **P0**: a wrong side, live on main.

## The defect

To say whether a point of a torus lies in a face, the kernel walks along the torus's circles and reads where each leg of the walk crosses the face's edges. A leg along a parallel is read by the parallel's own plane. By the crest that plane all but touches the torus. A spline edge stands off its torus by up to its certified error, and there a small stand moves the crossing far along the leg. The meeting's reach holds nothing for it, so the walk takes the crossing at the wrong place, and names the wrong side.

**The row**: `work/cpair/a-parallel-leg-by-the-crest-reads-a-spline-edge-off-its-torus-without-the-reach-that-costs.md`, on `embed/leg-over-edge`. It says that no wrong answer has been seen. The review of PR 10052 has now shown one, at `TorusFaceRegion::contains`: the strip between two Villarceau circles of the torus (2, 0.5), each carried on eight rational quadratic arcs with one centred on the crest crossing, the face's tube moved ±0.9e-9 under them, stations 3e-4 to 0.1 radian from the crest. 56 of 512 are wrong at the band (0.5e-9, 1e-9), up to 7.5e-8 m from the edge, and 16 of 512 at (1e-9, 1e-8). With the face not moved, none. The probe is on `embed/leg-over-edge-review-c3669c` (`crates/topo/src/review_probe.rs`), the report on `analysis/reviewer-compare/embed-1222`, `analysis/reviewer-compare/embed/PR-10052-R1.md` (its MAJOR only).

## What it asks

**First, in an hour: a design message**, `LEG BY THE CREST DESIGN`, before you build. The options are yours to find; the row has one lead, the reach widened from the edge's own certified error. Answer these in it:
- **The class.** Which pairs of the direction table (`direction`, `curve_pair/on_surface.rs`) read an edge across a leg's own plane, or a leg across an edge's, where the two may be nearly tangent to the surface, with no term for how far the edge stands off it? PR 10052 gave the term to one arm. Is there one place that should hold it for all, and would `stand` then be that?
- **Where the edge's stand comes from.** For the closed-form edges PR 10052 bounds it from the shapes. A spline has none: is its certified error at hand in the region (PR 9992 gives the stops theirs, `EdgeErrors`, on `embed/trim-error-without-locus`), and what holds where none is certified? Where the stop is read at the band, does the leg have to take the band too?
- **What it costs**: stations that main places rightly and you would leave undecided, on edges that lie on their torus and on edges that do not.
- **Other carriers.** Is there a cylinder, cone or sphere leg whose plane can be nearly tangent beside a spline edge? If not, say why in a line.

Move the row to `work/embed` with `git mv`, keep its id, put `priority: P0`, `cost: M` and the demonstration in it, and set it `dispatched`. CPAIR has no orchestrator; leave a line in its log.

## Rows and evidence

- The review's fixture, at the door, both scalars, both bands: no station wrong. Stations on edges that lie on the torus: none lost that main places, or each one named with its reason.
- The table of the review (right, wrong, undecided) for main, for PR 10052 and for yours.
- A mutant for each term of the argument.
- The tour's verdicts and time (`demos/tour`'s `embed_walk`) against your base, and `sweep`'s slow set.

**Review tier: dual, letter M** (EMBED orchestrator, 2026-12-23, before any draw): a wrong side is a silent wrong verdict, on a short argument about a near tangency that two reviews have now had to look at twice. Write the tier in the row.

**Report** as `LEG BY THE CREST READY <head>`. No PR; I open it.
