# EMBEDCHART both-shared: census before and after (MEASUREMENT ONLY)

Unit `embedchart/both-shared` (PR 8129). Harness: `embedchart/remeasure-main-D`
(`8df5531b6`) merged with main `2e381f385`; the unit's `injective.rs` diffs
applied on top in steps (`fix1`: corner + no past + graph over two edges;
`fix2`: a run stuck against a stuck partner, superseded; `fix3`:
`unsigned_against`, read off the boundary). Dev profile, opt-level 1. Each
test one per process, `TMP_GATE=1` (every finished solid asked
`clearance::embedded` at the at-rest doors, never acted on).
`census-before.txt` is main's injective with the prints; `census-after3.txt`
the unit's head. `summ.sh` reduces each log to verdict counts and refusal
exits (site@depth, arm, exit, both presentations).

| witness | before | after | exit after |
|---|---|---|---|
| pencil (renamed `a_pencils_cut_holds_above_and_refuses_below_at_its_walls_seam`) | f64 24E/8R, Interval 14E/6R | same | both-stuck d0, cylinder `Structural` × cap `Local` (`unsigned_against`) |
| `a_ruling_across_an_ellipse…` | 13E/4R | **17E/0R** | — |
| `rims_crossing…` | 162E/18R, both-stuck d0 | 162E/18R | both-stuck d4, cylinder read past one arc × plane four walls |
| `the_boolean_reads_a_grazing_vertex…` (fails on main at `:396`) | 61E/10R, all both-stuck d0, 71 s | first 72 asks 61E/11R, 14 distance-walk floors + 1 departure floor; timed out at 600 s | EMBEDWALK row filed |
| `reach_cone_split` | 492E/102R | **548E/46R** | both-stuck d0, cone `Structural` × plane `Local` |
| cone-apex families | 102E/62R, 2 Crosses | 104E/60R, 2 Crosses | both-stuck d0 |
| `a_split_cone_refuses_on_a_pair_holding_its_wall` | pinned ≤16 splits | passes (fix2 alone: 89 splits, red) | both-stuck d0 |
| `a_nodes_corners_hold_and_its_lens_refuses` | passes | passes, every refusal `SecondOrder` | lens |
| new `a_wall_and_a_cap_sharing_two_arcs_of_one_ellipse_hold` | — (f64 refused on main, as `a_ruling_across`'s unions) | f64 holds ×10 poses; Interval refuses ×10 | wall `Structural` (bracket frames, `one_conic` false) × cap four walls |

No ask moved from `Crosses` or a pinned refusal to `Embedded`.
