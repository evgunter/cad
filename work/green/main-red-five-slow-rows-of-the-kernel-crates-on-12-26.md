---
id: main-red-five-slow-rows-of-the-kernel-crates-on-12-26
kind: issue
title: Main red: five slow rows of geom-brep and editor-core at 8c4785e1ffb: the far conic's graze, the tilted cut's leaf count, the point replay's parity, and two revalue rows
status: open
opened: 2026-12-26
priority: P1
cost: M
---

Found by ATTEMPTS while checking PR 11050, whose tree gives the same readings.
Each was run on main `8c4785e1ffb` (2026-12-26), at the default ε, in the `ci`
profile, and fails there. None is bisected.

| row | what it reads |
|---|---|
| `geom-brep curve_face::pose_rows::a_graze_of_a_far_centred_conic_is_read_wrong_nowhere` | read wrong: 1 and 104 of about 1,150 and 1,840 at centres 1e5 and 1e6 away one way, 3 and 76 the other. It draws its own seed: `CAD_FUZZ_SEED=0xeb88af6bae9e192c` on main, `0x080eaf83aafeb895` on the PR. A build in the `test` profile of main at `5de39d1970` passes at the second seed, so the profile or a merge between the two may matter |
| `editor-core::all a_tilted_cut_read_on_a_later_aim_certifies_whole::a_tilted_cut_read_on_a_later_aim_certifies_with_the_door_shut_or_open` | door shut, ± 0.2: certified and splits (16, 15), pinned (18, 17) |
| `editor-core::all witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents` | pinned to stop at vectors that part on `cup`; it stops at "the ball's premises are not on the vector" |
| `editor-core::all revalue_corpus::revalue_loft_prism` | pinned to compare under `Apart`; it compares in step, with six flips of `topo::CensusRead::EdgesParallel` that no row owes |
| `editor-core::all revalue_corpus::revalue_heat_sink_fins` | 21 steps unread under `topo::ShellWitnessRead::Side` and none under `topo::SolidPointRead::Read`; pinned the other way round |

Three more `revalue_corpus` rows are red there, `boss_union`, its apart row and
`plate_param`'s, with `cut_cylinder`:
`work/green/main-red-two-revalue-rows-count-other-steps-since-10657s-pins.md`.

The second and the third may be better answers than their pins (fewer splits for
the same volume, a parting that went away). That is not looked into.
