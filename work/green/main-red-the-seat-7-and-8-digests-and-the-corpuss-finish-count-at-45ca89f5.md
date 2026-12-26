---
id: main-red-the-seat-7-and-8-digests-and-the-corpuss-finish-count-at-45ca89f5
kind: issue
title: Main red at 45ca89f5: the seat 7 and 8 digests of cut_cylinder, part_select and kitchen_sink moved, and the corpus runs 355 finishes against its pin of 417
status: closed
closed: 2026-12-26
pr: 11277
opened: 2026-12-25
priority: P1
cost: M
---

Three slow-set rows of `editor-core` are red on main at `45ca89f55d`, at
the default ε, local, at CI's opt-level. No open row held these readings.
PR 10389 merged just after that commit, and at `c208f5646f`, with it in,
every value below is the same, so it moved none of them.

- `seat8_split_lowering::the_split_documents_evaluate_to_their_committed_digests`
  (`crates/editor-core/tests/seat8_split_lowering.rs`) and
  `seat7_sweep_lowering::the_sweep_documents_evaluate_to_their_committed_digests`
  (`crates/editor-core/tests/seat7_sweep_lowering.rs`, which holds the
  first and the third):

  | document | pinned | read |
  |---|---|---|
  | `cut_cylinder` | `0xc719d5fab17fe4a7` | `0xfc485fece19b6611` |
  | `part_select` | `0x8606960edf7564be` | `0xa8433aeaea96de44` |
  | `kitchen_sink` | `0xa19a725f8f6c5499` | `0x5e9b4e1d75188b98` |

  They are the three corpus documents that hold a split. The digest reads
  bodies and name tables, so one of those moved.
- `corpus_finish_count::the_corpus_runs_its_pinned_count_of_finishes`
  (`crates/editor-core/tests/corpus_finish_count.rs`): 355 finishes,
  pinned 417. The pin's doc gives `kitchen_sink` 20, `die` 114 and
  `revolves_on_one_axis` 8, and those three still read so, so the fall is
  in other documents.

## A fourth document, and a range (PERF, 2026-12-25)

- `split_pinch_keeps::the_kite_moats_subtract_names_its_edges_where_its_result_stands`
  is red too, on a body with a split: pinned `13253610302128117418`, read
  `426598058748309287` on main at `660d35cfd`, default ε.
- The digests above held at main `5ad94b855`, and read as in the table at
  `660d35cfd`. The one merge between the two that touches
  `crates/topo/src/splitting` is PR 10682 (`a6d8a9c36`), so it is the likely
  cause: not bisected, and nobody has judged the new bodies. The digest reads
  what each name denotes, so a cell that moved to another place in its body's
  order can move it.
- PERF's PR 10961 re-pins the kite moat for its own move alone, so the row
  stays red until this one is judged.

## Owed

Find the merges that moved them, judge the three documents' bodies, and
re-pin with the reasons. Not bisected.

## 2026-12-25: the digests re-cut; the finish count is still owed (GREEN, lane C, PR 11173)

**The seat digests moved at BOXFINISH PR 10682** (merge `a6d8a9c36aa`, a split pairs its
crossings face by face). A first-parent bisect over the merges after UX PR 10749 (which re-cut
the digests for a new spelling): green at `dd770831337`, red at `a6d8a9c36aa` with the values
above. Each document's evaluation was dumped on both trees: no vertex, face or count moved; the
section edges' curves are stated from the plane's other side (on `cut_cylinder` the ellipse runs
the other way round, its ends' bits the same), and the plane record they cite moves with them.
Re-cut in seat 7 and seat 8 with that line.

**The finish count is not PR 10682's**: 355 on both sides of it, as at `45ca89f55d`; main
`9553aac6b8c` reads 360. It passed in nightly 51517239357 (main `b5f71c32d3`). Not bisected yet.

## Closed (GREEN, lane C, PR 11277)

**The finish count fell at UX PR 10277 and rose at UX PR 10773**, and both are re-blessed with
their reasons in `corpus_finish_count.rs`, at 360. Counted per document on each side:

- **417 to 355 at PR 10277** (merge `71304262e1a`, a cut across a rounded edge no longer warns of
  its own crossing; first-parent bisect, green at its parent `7ded099c834`). Fewer coincidence
  cautions offer an edit to check, and each checked edit evaluates a copy: die_composed_tour
  69 to 26, die_tool 21 to 8, die_pips 6 to 3, die_composed 7 to 4, no other document moving.
- **355 to 360 at PR 10773** (merge `cf0cc3eb55d`, the door proves each asking row on its cut and
  keeps the answer; bisected on kitchen_sink's count, 20 at `25653778f81`). Only kitchen_sink
  moves, 20 to 25. A backtrace at each finish puts the five under the door's replay, 12 to 17:
  two splits, an extrude, a combine and a revolve.

**The kite moat** is not this row's any more: PERF PR 10961 re-pinned it after PR 10682, and it
has moved again since. Main `9e4c0fc6a0e` reads `10052852383807966776` against that pin, and
`the_kite_moats_cuts_name_alike_placed_and_moved` is red beside it (4 cut faces, 2 wanted).
`main-red-the-kite-moats-digest-since-its-pin-of-12-24` holds both, with these readings added.
