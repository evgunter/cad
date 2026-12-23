# PR 9856's fix pass (a rest's head read beside a trim edge on any carrier)

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). **Branch:** `embed/rest-head-edge-any-carrier`, PR 9856, head `75777d058d`. Merge `origin/main` first.

**The review**, approve-with-fixes with no MAJOR: `git show origin/analysis/reviewer-compare/embed-1222:analysis/reviewer-compare/embed/PR-9856-R1.md`. Read it in full; read no other file there. Its probes are on `embed/edge-stratum-review-9c3f17` (`crates/topo/src/clearance/part_distance/edge_probe.rs`; mutants switched by `EDGE_MUT`). Take what you need from them, adapted; the branch does not merge.

No wrong `true` was found, and the inequality holds. What is wrong is which parameter the search starts from. On some spline edges it takes the wrong branch, reads `None`, and leaves in place the very defect this unit closes.

## Code (`farthest_from_edge` and `foot_near`, `crates/topo/src/clearance/part_distance.rs`)

1. **The nearest foot, not the first inside the span** (m1). Near a corner at a closed spline's seam, a piece beside the end branch is read against the start branch. Taking the first foot within the level does not repair it; the reviewer measured that. Taking the nearest does.
2. **A seed in the edge's own parameter** (m2). `project_seed` on `whole_net()` answers in the stored data's parameter. A `Periodic` run back, or on a span past its base turn, needs the carrier's. Reach it through a door of `geom` that knows the map, or seed by places over the edge's own `(a, b)`. No call here may read a parameter off `whole_net()`.
   - Say how many places, and why that many finds the branch. A fixed count is not sound to rely on for a long spline of many spans, and what it misses must be a cut and not a lost head: say which it is.
   - **Answer the reviewer's question about a second foot search**: `Curve3::foot_within`, `settle_foot` and `point_walk` (`crates/geom/src/curves/on_carrier.rs`) already settle branches, holds and ends. Measure one of them here in place of `foot_near`. If its cost or its logged admission rules it out, keep `foot_near` and say so with the number. If it does not, use it, and `foot_near` goes.
3. **A far edge costs almost nothing** (m6). Today `None` comes after the sweep and up to three searches: about 4 ms for a 60-point spline, unoptimised, for every edge and piece, and again about the middle. Refuse a far edge first: a lower bound on the distance from the stretch's first end to the edge's box or control hull, past `level`, is `None` at once. `None` is always sound here, so the cull owes no proof beyond that bound. Use an existing box or hull door. Then measure:
   - the reviewer's per-call table again, far and near;
   - the necks (0.36 s and 0.40 s on this head, 0.20 s and 0.14 s before it) and the lens;
   - one body whose face carries a hundred or more spline or arc edges.
4. **`s₀ = s₁` on a spline edge** (n1): if reading the point's own rate is a line or two, do it. Otherwise name it in the doc's list of `None`s.
5. No `Vec` for each edge and piece.

## Rows

Each goes red with its condition dropped; name the mutant and the row in the tracker's list.

6. A closed spline edge with a corner at its seam, at two corner angles (0.5 and 1.5, say), a head along each branch. Its leave is a closed form or an independent search.
7. A periodic spline edge: over the base turn, on a span past it, and run back.
8. **The ½** (m3): the reviewer's trapezoid. ¼ reads a wrong `true`.
9. **An edge known only to a box** (m4): the ends' distances read by `lo` must go red.
10. `slope`'s sign: the reviewer could not tell whether a row can hold it. A creased pair may. Try one; if you find none, say so in the list.
11. A **body** for m1 if one is cheap: a prism or loft over a closed spline with a corner at its seam, whose neighbour's edge leaves the face there. Read its rests through the harness the lens uses. If it is not cheap, say what stopped you.

## Sentences

12. "A poor foot costs length and a cut" (m5), in the doc and in the row: say what a foot on the wrong branch costs.
13. The cost in the row (m6), from what you measure in 3, and "read a far arc off with no trigonometry", which fits the necks and not every far circle.
14. n2: the mutant list names each row by its function.
15. `FOOT_STEPS`' doc; the 130-column line; the doc's length, now that which foot matters is what it must say. `heads_hold` places its stations by a door the reading's last arm also asks, so it is not wholly "found apart from the reading": say so.
16. The lens fixture matches poses by their name strings (`Posed::back`, `every_pose`, `contains("turned")`): match on the pose itself.

I do the PR body. Do not edit it.

## Checks

topo at the `ci` profile; the unit's rows at ε 1e-6, 1e-9 and 1e-12; the slow rows your diff edits; the lens and 48-body rows; clippy, fmt, `scripts/gates/`, the rustdoc step for topo, `work.py lint`. The endpoint census (`geom-core` `all`, `certified_endpoint_census`) is green on main at `injective.rs` (469, 191): keep it so, or disposition what you add.

**Marker:** `EDGE STRATUM FIXED <head>`, then the common report, each item above answered by number. Then hold the head still.
