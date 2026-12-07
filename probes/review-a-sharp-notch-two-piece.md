# Review A probes, PR 8681 at 48c1a55071

Dev profile, opt-level 1. Each mutant applied alone to the frozen head, then reverted.

| mutant | edit | rows run | result |
|---|---|---|---|
| M1: no `continued` widening | `graph_pieces`: `(along.whole \|\| (continued && false))` | topo lib `test(notch)`; sweep `a_torus_wall_corner_against_its_cutting_plane::the_fat_rings*` | lib 18/18 green; **both body rows red** (narrow bar :360, wide bar re-pin :289) |
| M3+M5: no `wedge_advances` gate in `present_notch`, no `walls_run` in `graph_read`'s notch arm | `(false && wedge_advances(..) == Some(false))`; `is_some_and(\|e\| true \|\| walls_run(..))` | topo lib `test(notch) \| test(wedge)` (78); sweep `a_torus_wall_corner_against_its_cutting_plane:: \| germ_plane_torus` (34) | **all green** |

Head itself: topo lib `test(notch) | test(a_curve_read_through_a_corner_spans_under_a_turn) | test(wedge)`, 79/79 green.
