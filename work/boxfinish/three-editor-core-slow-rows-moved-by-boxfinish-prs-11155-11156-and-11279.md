---
id: three-editor-core-slow-rows-moved-by-boxfinish-prs-11155-11156-and-11279
kind: issue
title: Three slow editor-core rows read otherwise since BOXFINISH's PRs 11155, 11156 and 11279: the ball's witness holds no premises, the heat sink's fins leave none unread, the tilted cut splits less
status: open
opened: 2026-12-28
priority: P2
cost: M
---


## What

Three slow rows of `editor-core::all` read otherwise on main `8d9204a1f14` than they did on 12-25, each since a BOXFINISH merge. Bisected locally by GREEN lane B over main's merges from `977a256b55`, at the default ε. None of the three PRs mentions its row, so none is re-blessed; each is pinned at main's reading, citing this row.

- `witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents`, since PR 11279 (`6062b7c09d7`, "Check 6 reads a sphere's seam region where a face holds a wrap tip"; green at `c90a78fffc4`). The row was pinned to stop on the cup's vectors parting (`work/embed/the-cups-witness-and-point-replay-vectors-part-since-7974.md`). It now stops earlier, at every ε: on a ball beside a block, "the ball's premises are not on the vector: {}". The witness vector of the ball holds no premise at all, so `SphereFaceRead::CircleFit` is not on it.
- `revalue_corpus::revalue_heat_sink_fins`, since PR 11155 (`f070351d4f1`, "which side a complex lies on is one question"; green at `c77d42a4c02`). The row pins 21 steps unread under `topo::SolidPointRead::Read` at the default ε (3 at 1e-6 and the least ε); there are none now, at any ε. The PR made the side one question (`ShellWitnessRead::Side`) with the points read on the way dropped from the record, so steps that the row counted under `SolidPointRead::Read` may no longer be on it. The row's own message asks, before the pin is moved, whether a computed value re-enters as a constant.
- `a_tilted_cut_read_on_a_later_aim_certifies_whole::a_tilted_cut_read_on_a_later_aim_certifies_with_the_door_shut_or_open`, since PR 11156 (`bd104e0bf97`, "A join compares no two pairs whose order moves nothing"; green at `0baf723a35c`). Door shut, ± 0.2: the cut certifies in 7 leaves with 6 splits at every ε, where the row states 16 and 15. Fewer splits for one certified cut may be the better answer.

## What would close it

For each: decide whether the new reading is the right one. Where it is, the row states it with the PR's reason; where it is not, the change that moved it is mended. The ball's empty witness vector is the one that may hide a lost reading.
