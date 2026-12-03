# EMBEDCHART — review: both-shared

Read `briefs/review-common.md` (same branch) first; it binds.

- **PR**: evgunter/cad 8129, branch `embedchart/both-shared`.
- **Frozen head**: `0b71b65e82217d6b17bf986f2a391de09e80ac90` (main
  with PR 8073 merged in; if the branch moved, review the head you
  fetched and say so).
- **Implementer brief**: `briefs/both-shared-corner.md` and
  `briefs/trace-then-fix-common.md`.
- **Row**: `work/embedchart/a-corner-whose-two-edges-are-both-on-the-shared-cell-is-read-on-no-chart.md`.
- **Measure branch**: `origin/embedchart/both-shared-measure`
  (`measure/both-shared.md`; MEASUREMENT ONLY).
- **Probe branch**: `embedchart/both-shared-review-<your letter>`.

`corner_of` now names a corner whose two edges are both on the shared
cell (`Corner::both`, reading the lower-keyed arc so both faces read
the same one). `reading_in` reads it only at a straight angle: one
conic decided by `continues`, or one run of the two curves on a chart
with no periodic axis whose next edge is not decided to lean. No
`past` is read, because the run lies on the two shared arcs. `graph_of`
now accepts a second shared edge and two runs onto the same edge from
the same end as one graph, with the slope bound over both faces' reach
of that edge. `unsigned_against` (said to be a cost guard only) marks a
face stuck against a partner stuck at the same vertex, so the pair
refuses at once instead of at the depth floor.

## Claims to falsify

1. **Every zero point is on the shared cell.** The PR's argument for
   reading no `past`. Build a corner where one of the two shared arcs
   leaves the cell, or where the run continues past `V` off the shared
   cell (a periodic chart's copy, a conic whose other branch re-enters,
   a run that is one conic by `continues` but whose stored arcs are
   two statements). Check whether it certifies.
2. **The straight-angle gate.** A real corner (any angle off π, decided)
   must stay unread. Find angles near π inside and just outside the
   band, a tangent (lens) node, and a straight angle that `continues`
   confirms by an `f64` comparison. The lens must refuse `SecondOrder`
   in every leg of `a_nodes_corners_hold_and_its_lens_refuses`.
3. **`graph_of` with two running faces.** Two runs from the same end
   counted as one graph: build two faces whose runs leave the same end
   on opposite sides, or one that turns back, and check the separator's
   sign on each. The slope bound over both faces' reach: the PR did not
   mutate it ("no fixture reaches it beyond the planar unit row").
   Write a fixture that does, and a mutant.
4. **`unsigned_against` certifies nothing.** Confirm by mutant that
   dropping it moves only cost, and that it never turns a refusal into
   a certificate or a `Crosses` into anything else.
5. **The re-pins are true.** `a_cone_cut_out_through_its_base…`'s
   `BASE_CUT_BESIDE_THE_WRAP` moved from refusing to `Embedded` in every
   pose at both scalars: check those bodies are embedded and that the
   certificate is the reading the PR says (the base reads the rim
   through the wall's wrap vertex, signed by the cone's carrier). The
   pencil row's rename: check the refusal is the cylinder's seam corner.
6. **No `Crosses` became `Embedded`,** on bodies the PR did not ask.
   Build a pair sharing two arcs that genuinely crosses near `V` and
   check it reads `Crosses` or refuses.
7. **The contract change.** `graph_of` and the both-stuck test now
   accept shapes other readers assumed absent. Read every caller.
8. **The §5 sweep.** The PR's blind spot is "one shared edge" spelled
   under other names; it grepped five spellings. Look for more.

## Siblings and main

- `embedchart/lens-pencil` (in flight) builds the lens's second-order
  reading on this PR's both-shared home; note anything that would make
  that hard.
- `embedchart/vertex-curves` (PR 8138) is open on `vertex_corner`.
- Main's reds, out of scope: `ruled_region…a_cones_circle_legs` (30 vs
  29) and the nodes row's ∪-mirrored-at-Interval leg (since PR 8075,
  `work/green/main-red-the-nodes-union-at-interval-holds-mirrored-against-its-pin-since-past-corner.md`,
  traced by its own lane).
- The PR's design question (a plane's four walls at a vertex read as a
  `Pair`) is filed, not built; do not review it as a missing fix.
