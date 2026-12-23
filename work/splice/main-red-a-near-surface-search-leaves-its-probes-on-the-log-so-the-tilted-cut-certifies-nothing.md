---
id: main-red-a-near-surface-search-leaves-its-probes-on-the-log-so-the-tilted-cut-certifies-nothing
kind: issue
title: Main red: the search for where a span leaves a surface records its undecided probes on the node, so the tilted cut certifies no leaf
status: dispatched
opened: 2026-12-23
priority: P1
cost: M
branch: scalar/a-searchs-probes-are-not-the-bodys-questions
---


Found by PR 10008, measured on main `344dffef6e` alone (editor-core's
slow set, default ε). Red there, green at `6659421d51`:

- `a_tilted_cut_is_read_through_the_door_interval`, four rows. At ±0.025
  the cut certified whole; all 64 leaves of it are now refused `Budget`,
  undecided. One of the four fails at `f64`: the witness's verdict vector
  changed (`the_tilted_cuts_certified_set_ends_short_of_its_real_change`).
- `a_gather_carries_its_finished_members::at_the_pair_the_census_between_carried_members_finds_the_overlap_in_one_place_and_none_apart`:
  "door shut, apart", the census escalates and finds nothing definite.
  **Not traced**, and it may be another cause.

**The cause read for the first group.** `near_surface`
(`crates/geom-brep/src/curve_face/stretch.rs`, since `93b54b7baf`, PR
9799) halves between a probe read on and one read off to find where the
span leaves the surface. A probe not decided past the band "is not, and
the probe steps on", so its undecided reading is part of the search and
not a question the answer rests on; but it is decided through
`k_stats::decide`, and its escalation stays on the node. The halving goes
toward the band's edge, so over a box some probe nearly always lands
there. Inferred for main's own leaves, whose deciding predicate was not
printed. With PR 10008 the same leaves name it: refused at once,
`SliverTerminal { curve_face_near_surface }`, the tighter reading lying
wholly in the band.

It is beside
`a-stretchs-halving-stops-on-a-tie-its-own-steps-build-so-the-lanes-halve-differently`,
the same loop's stopping rule, and that repair does not touch this.

**A repair to weigh.** The search as one question of the reader door
(ERROR-DESIGN E6, a reader owns its attempts): the run's end recorded,
its probes superseded.

## Four plate rows red beside it (2026-12-23, from PR 9530)

Red on main at `42c927aa72` (probe run 51342022834, default ε), with the four
tilted-cut rows, and green on PR 9530's branch at `574ec731a2`, whose main has
no PR 9799 (run 51280850259):

- `docm9_range::the_directed_search_and_the_level_drive_prove_the_plates_seed_alike`:
  the high side stops on `SliverTerminal { curve_face_near_surface }`.
- `witness_premises_rows::members_of_the_plates_certified_leaf_build_as_the_witness_did`:
  its one leaf is refused `SliverTerminal { curve_face_near_surface }`.
- `docm9_range::the_plates_narrow_hole_radius_leaves_certify_against_their_witness`:
  over `[0, ε/4]` the one leaf is refused `sliver_terminal`; the message prints
  no predicate.
- `witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents`:
  the vectors part on `["plate_param", "cup"]` where `["cup"]` is pinned.

The first two name this row's search on main. The other two are on the same
plate, so this cause is likely for them and is **inferred**. PR 10097, which
changes the same loop's steps and moves `plate_param`'s decisions, merged after
that run; whether any of the four is still red with it is not measured.

## Four revalue rows red beside it (2026-12-23, from PR 9852)

`revalue_corpus::revalue_boss_union`, `revalue_plate_param` and their two
`_apart_to_its_parting` forms fail on main `16328afb9f` alone (probe run
51336257797, default ε): "a decision the f64 channel escalated", 21 of them for
`boss_union` and 10 for `plate_param`. The message counts them and names none.
The first two passed on PR 9852's branch at `a59b3bd8e6`, whose main has no
PR 9799 (run 51273398748); the two `_apart` forms were off their pins there
already, for the cause `main-red-three-revalue-rows-move-off-their-pins-on-eb7d6574d6`
holds.

This row's cause is **inferred** for them: both records hold
`curve_face_near_surface` decisions (45 and 24), and an undecided probe left on
the record is what the test refuses. `plate_param` also parts on a
`curve_face_stretch_order` tie at ±1e-23, which PR 10097 is about. It merged
after that main; whether any of the four is still red with it is not measured.
