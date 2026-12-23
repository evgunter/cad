# 8634 with `embed/rest-ask-wired`: what was taken

Scratch branch only. Parents: 8634 at `6e767eccfe`, `embed/rest-ask-wired`
at `daffa18c0b`. The real merge starts here. `clearance.rs` had no conflict.

## `injective.rs`, 17 conflicts

| # | Where | Taken |
|---|---|---|
| 1 | the pencil site's doc | both, joined |
| 2 | `Facts::of`, the ties | no tie dropped for its arm; main's `parting`; the `arm` kept as an option, for `arc_pencil` alone |
| 3 | `with_tie_between` fixture | main's |
| 4 | `parts` and its doc | 8634's: gone |
| 5 | `tied_apart` | main's `tie_alone`, 8634's `Depth` |
| 6 | `tied_parted` | main's `tie_plane`, 8634's `Depth` |
| 7 | `sides_parted` | 8634's sign and depth, inside main's split-out function |
| 8 | `TiedSide::reach` | 8634's: gone |
| 9 | `tied_read` | main's `leaving_over`; no width |
| 10 | `opens_within_band`, `PlaneCorner` | 8537's: gone |
| 11 | `pencil`'s curvature | main's `curvature_along`, 8634's sign |
| 12, 13, 15, 16 | the pinched-vertex rows | 8537's and 8634's rows on main's fixtures (`walk`, slices) |
| 14 | the rows after them | both sides' |
| 17 | the graph fixture | 8634's: gone |

`docs/predicate-dimension-audit.md`, one conflict: 8634's rows, main's
`tied_vertex_normal` row, and `arc_pencil` named at the pencil's.

## Changed where git saw no conflict

- `tied_at_a_limit` (PR 9990): admits a stuck pair where 8634's
  `sides_parted` at the vertex is `Within`. Its lean guard goes with `reach`.
- `arc_pencil` (PR 9903): main's reading, unchanged. The tie's parting along
  the walls' normal is decided past the band at the tie's own arm
  (`tied_vertex::parting_along`). An arm that does not certify refuses.
- `unit_iv` kept: it stood in the block 8537 deletes (conflict 10).
- Rows: `with_stated_runs` to `with_runs`; `read_two` loses its arm and the
  assertion on it; `one_loops_corner_is_read_on_no_ringed_face` goes with
  `PlaneCorner`; new
  `a_past_curve_on_a_chart_skewed_along_the_ray_is_read_by_its_bridge`.

## What `pencil`, the two-arc form, gates on after the merge

Each plane's side; the residual within the band, in metres; the relative
curvature along the arcs' bisector, one sign and no band; each arc's turn.
Main holds that curvature past the band as a sagitta at `extent_of`, the
kept run this pair of PRs removes. A lens's node holds no tie, so there is
no arm of tier 3's to hold it at.

A lens whose walls stand in the band of each other is refused before the
question: the shared arcs' own dihedral is in the band
(`topo::lens_cut_short`, new rows, both scalars). Take them in the merge.
