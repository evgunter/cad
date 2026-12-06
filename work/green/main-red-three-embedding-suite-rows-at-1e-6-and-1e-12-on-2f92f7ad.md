---
id: main-red-three-embedding-suite-rows-at-1e-6-and-1e-12-on-2f92f7ad
kind: issue
title: Main red (ε rows): three rows of the embedding suite are red on bare main 2f92f7ad7b at 1e-6 and 1e-12, none filed
status: closed
opened: 2026-11-30
priority: P1
cost: M
closed: 2026-12-03
pr: 8085
---


Red on bare main `2f92f7ad7b` (30 Nov), measured by EMBED's merge lane
while verifying the landing branch `embed/wave3-land` (`711248214a`): it
ran `-p sweep` `self_intersection_proves_injectivity::` at
`CAD_TOLERANCE_EPS=1e-6` and `1e-12` on the landing tip and then each
red on bare main at the same ε. All three are red on bare main with the
identical panic text, so none is the landing's. The default ε is green
for all three. A fourth red at 1e-12,
`a_folded_oblique_cut_reads_violated_off_its_corners`, is known (its pin
says it stops on a budget and the row now passes).

| row | ε | panic on bare main |
|---|---|---|
| `footballs_crossing_beside_an_apex_never_read_embedded` (suite line 1043, panic at `:1001:9`) | 1e-6 | "footballs of R = -0.9 and -0.5 moved 1.3019022789855246 read their crossing at f64: … `Refused(Budget { stop: Pairs { max_cell_pairs: 1024 }, a: 1v3, b: 2v1 })` … discharged: 461, splits: 1021, abandoned: 562" |
| `a_metric_bound_reads_a_violation_past_a_refusal` (panic at `:6059:9`) | 1e-12 | "a refusal is met, and the walk ends after the violation: `CellReceipt { candidates: 35, discharged: 4276, violated: 2553, refused: 0, splits: 29341, outside: 165, abandoned: 22547 }`" |
| `a_split_cone_refuses_on_a_pair_holding_its_wall` (panic at `:7757:13`) | 1e-12 | "the wall cut on the grid Mirrored at Interval: embedded: `Refused(Uncertified { a: 1v3, b: 6v1, shared: Edge(7v3), arm: Departure })`" |

Whose each is, as far as the names say (not traced):

- The footballs row asks a crossing beside an apex and now runs out of
  pairs at 1e-6. The spindle sheet's window landed with EMBEDWALK's
  PR 7769.
- The metric-bound row is EMBEDWALK's (the verdict door's probe past a
  refusal): at 1e-12 no refusal is met on its body any more.
- The split-cone row was written by EMBED's conic-symmetry unit
  (PR 7640) and rewritten by LATHE when a full revolve's wall became
  one band (`f2ca310fd0` to `8fcac91dd9`). At 1e-12 its mirrored wall
  cut refuses at `Interval` where the row says it holds. EMBED's
  cone-image lane (PR 7605) is re-measuring every cut cone on the
  one-band wall and will say what it reads there.

Each needs one run at its ε on the commit before its last edit to say
which change moved it. Whoever takes one moves it to its owner's slate.
(EMBED orchestrator)

## Closed

Held and filed, one row per test (PR 8085, GREEN U27). Each is `test_utils::pinned_red::row` at its ε, with the texts re-read on main `d21a7a0eb7` (probe run 47049820759).
- `footballs_crossing_beside_an_apex_never_read_embedded`, 1e-6: written by PR 7769 and red at 1e-6 since it merged. Filed as `work/embedwalk/footballs-crossing-beside-an-apex-run-out-of-cell-pairs-at-1e-6.md` (P1).
- `a_metric_bound_reads_a_violation_past_a_refusal`, 1e-12: green 11-25, red 11-26. Filed as `work/embedwalk/a-metric-bound-meets-no-refusal-on-its-body-at-1e-12.md` (P2).
- `a_split_cone_refuses_on_a_pair_holding_its_wall`, 1e-12: LATHE's one-band rewrite in PR 7414 is the suspect. Filed as `work/lathe/a-split-cones-mirrored-wall-cut-refuses-uncertified-at-interval-at-1e-12.md` (P2).
