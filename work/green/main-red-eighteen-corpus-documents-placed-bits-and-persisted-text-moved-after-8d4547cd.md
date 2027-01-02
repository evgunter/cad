---
id: main-red-eighteen-corpus-documents-placed-bits-and-persisted-text-moved-after-8d4547cd
kind: issue
title: eighteen corpus documents' placed bits, persisted text and name words moved on main after 8d4547cd, pinned unjudged
status: open
opened: 2026-12-10
priority: P2
cost: M
refs: [8879, main-red-the-corpus-readers-left-red-by-path-sweeps]
---

Three editor-core slow rows moved on main for a cause other than `path_sweeps`. They still fail with `path_sweeps` taken out of the registry (attribution probe 48501957620, against probe 48501933796 on main plus PR 8879), and the id-masked f64 corpus digest (`m10_p_fence.rs` `the_corpus_geometry_is_bit_identical_with_ids_masked`) does not move. So no point or outcome moved. What moved is what the rows feed beyond geometry: ids, persisted text and name words.

- `perf2_name_keying_differential.rs` `every_corpus_documents_names_read_back_and_its_persisted_text_is_pinned`: 19 documents' persisted-text digests (axis_projection, blocks_on_one_floor, boss_union, corner_table, crossing_slots, die, die_composed, die_composed_tour, die_pips, die_tool, face_sketch, kiss_carry, kitchen_sink, measured_web, the three nested_islands, pin_in_bore, plate_param). The pinned values are already in both parents of `8d4547cd09` (2026-12-05), and the path-limited history of the pins last touches them at `76ae662983` (2026-11-26, merged by `8b164f8e9c`, PR 7414). The row is red with the same table at `059359cd12` (nightly 47756289266, 2026-12-07) and on main at `5c5bc159b1`.
- `edit_placement_corpus_bits.rs` `every_corpus_placement_places_its_body_by_the_pinned_bits`: 18 of the same documents' placed-body words (die 22 rows, kitchen_sink 9, die_tool 8, and others). The pins were last taken on 2026-11-26 (`76ae662983`).
- `name_words_corpus.rs` `every_corpus_name_reads_apart_and_forwards_within_the_refusal_budget`: without `path_sweeps`, the word totals fall from 45 330 / 317 306 to 45 322 / 317 258, and SAID_DIGEST moves.

PR 8879 pins all three at main's values, unjudged, and each re-pinned table cites this row. Bisect the first-parent range from `8b164f8e9c` (the merge carrying `76ae662983`, the last commit that touches the perf2 and edit_placement pins) to `059359cd12`, then name the merge and its owner. That one merge moved all three rows is assumed, not shown: bisect each row on its own, and expect more than one cause. That owner judges whether the new text, names and placements are right, and moves this row onto its own slate. Reproduce with `cargo nextest run -p editor-core --ignore-default-filter -E 'test(/^(perf2_name_keying_differential|edit_placement_corpus_bits|name_words_corpus)::/)'`, and remove `path_sweeps::document()` from `corpus::documents` to compare.

Filed by the GREEN path-sweeps lane.

## 2027-01-02 (BOXFINISH): four placements are off their pins again

`every_corpus_placement_places_its_body_by_the_pinned_bits` is red on main at the default ε (nightly 53253741203,
main bc01f4d6e92), on four of its 132 placements. Read on 2026-12-28 with main 68e3d227de6 and on 2027-01-02 with
main f563aab9b16, at ε 1e-9:

| document | node | computed | pinned |
|---|---|---|---|
| `heat_sink` | 6 | `0x0552548b444cc58d` | `0xc7e5be17b0d619ed` |
| `crossing_slots` | 10 | `0x030f039495bdc1e8` | `0x534acbe4fa022e68` |
| `nested_islands_105` | 14 | `0x60a3d20457d4b763` | `0xa40a239781375713` |
| `nested_islands_106_depth1` | 14 | `0x475486c469ede348` | `0xd500772a9211c128` |

Which merge moved them is not looked for.
