---
id: main-red-five-editor-core-slow-rows-refuse-or-recount-at-42c927aa72
kind: issue
title: Main red: four plate rows stop at or after the near-surface search, and a gather under a union certifies in 8 leaves where 16 is pinned
status: open
priority: P2
cost: M
refs: [9799, 9530, 9852]
opened: 2026-12-23
---

Five `editor-core` slow-set tests fail on main `42c927aa72` alone (hosted
probe 51342022834, default ε, the slow set included). PR 9530's and PR
9852's slow sets fail them with the same messages.

| test | what it says |
|---|---|
| `docm9_range::the_directed_search_and_the_level_drive_prove_the_plates_seed_alike` (`docm9_range.rs:914`) | the directed search proves nothing: its first side is not decided, `SliverTerminal { curve_face_near_surface }` |
| `docm9_range::the_plates_narrow_hole_radius_leaves_certify_against_their_witness` (`:975`) | over `[0, ε/4]` the plate's one leaf is refused, `sliver_terminal`; the message names no predicate |
| `witness_premises_rows::members_of_the_plates_certified_leaf_build_as_the_witness_did` (`witness_premises_rows.rs:285`) | the leaf is refused, `SliverTerminal { curve_face_near_surface }` |
| `witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents` (`:150`) | pinned to stop on `["cup"]`; the vectors part on `["plate_param", "cup"]` |
| `a_gather_records_its_gate_once_at_every_taker::the_gather_under_a_union_driven_certifies_its_leaves` (`:130`) | every leaf certifies, in 8 where the test pins 16 |

**Causes.** The first and third name the read that
`main-red-a-near-surface-search-leaves-its-probes-on-the-log-so-the-tilted-cut-certifies-nothing`
is about (PR 9799), and a repair there should be tried on them first. The
second and fourth are the same plate, so the same cause is likely and is
inferred. The fifth is not traced: fewer leaves for the same box, with
none refused, may be an improvement whose pin was not moved.
