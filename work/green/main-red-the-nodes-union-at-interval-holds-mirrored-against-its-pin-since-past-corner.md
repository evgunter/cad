---
id: main-red-the-nodes-union-at-interval-holds-mirrored-against-its-pin-since-past-corner
kind: issue
title: Main red in the slow set since past-corner: a_nodes_corners_hold_and_its_lens_refuses reads the on-the-grid union, mirrored, Holds at Interval against its pin of a refusal off the nodes
status: open
opened: 2026-12-03
priority: P0
cost: E
refs: [a-crosss-cap-and-wall-refuse-across-their-rim-at-interval]
---


Filed by `embedchart/both-shared` (PR 8129) on 2026-12-03.

`sweep::all self_intersection_proves_injectivity::a_nodes_corners_hold_and_its_lens_refuses`
(slow set) panics: "on the grid, ∪, mirrored across a generic plane at
Interval: refuses off the nodes: Holds". The row pins `∪` at `Interval`
refusing (`Budget` or `Uncertified { Departure }`) away from the nodes
(EMBEDCHART's `a-crosss-cap-and-wall-refuse-across-their-rim-at-interval`).

Run on main's tip `6d15c45ca` itself, dev profile at opt-level 1, on a lane's
box: red, the same message, in 49 s. On main `2e381f385` with PR 8129's
change it passed (265 s, the census door on), so the move came in with PR
8075 (`embedcorner/past-corner`, merged `94dde70c9`), which changed
`injective.rs`; its PR run did not take this slow test. Seen on PR 8129's
hosted `test (kernel)` job too. Not traced: which pair now holds, and
whether the holding is the cap-and-wall row's reading (then that row closes
and the pin moves to `Holds` for that leg).
