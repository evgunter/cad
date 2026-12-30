---
id: main-red-five-slow-rows-of-the-kernel-crates-on-12-26
kind: issue
title: Main red: five slow rows of geom-brep and editor-core at 8c4785e1ffb: the far conic's graze, the tilted cut's leaf count, the point replay's parity, and two revalue rows
status: closed
opened: 2026-12-26
priority: P1
cost: M
closed: 2026-12-28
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

## Closed (GREEN, lane B, round 12)

Each run on main `8d9204a1f14` and bisected locally over main's merges.

- **`curve_face::pose_rows::a_graze_of_a_far_centred_conic_is_read_wrong_nowhere`: settled.** Red at `8c4785e1ffb` at its seed `0xeb88af6bae9e192c` (run locally), green on main at that seed and at another, and in a GitHub probe at a random seed (run 52133562998). Bisected at that seed to BOXFINISH's PR 11694 (`4d76f476650`, "A run of a far-centred conic is read off a plane by its belly, as the arm reads it", which names this row and PR 11260 as its cause).
- **`revalue_corpus::revalue_loft_prism`: settled** by BOXFINISH's PR 11208 (`d51f3a2c14a`, "How two straight edges meet is one question"), which says that it cures this row. Red at `9ed4fcc26fc` just before it. At the least ε GREEN lane C's PR 11976 has since pinned it on `boxfinish/loft-prisms-revalue-row-launders-a-row-span-at-the-least-eps`.
- **`a_tilted_cut_read_on_a_later_aim_certifies_whole::a_tilted_cut_read_on_a_later_aim_certifies_with_the_door_shut_or_open`**: turned at BOXFINISH's PR 11156 (`bd104e0bf97`, after ATTEMPTS's re-pin in PR 11340; green at `0baf723a35c`). Door shut, ± 0.2, it now certifies in 7 leaves with 6 splits at every ε, where the row states 16 and 15. Not mentioned by the PR, so pinned at main's reading on BOXFINISH's `a-tilted-cut-read-on-a-later-aim-certifies-in-fewer-leaves-since-pr-11156` (P2).
- **`witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents`**: turned at BOXFINISH's PR 11279 (`6062b7c09d7`; green at `c90a78fffc4`), where the ball's witness vector holds no premise. GREEN lane C's PR 11976 pinned it on main at the same reading and merge while this round ran, on `boxfinish/a-ball-beside-a-block-lists-no-props-premise-at-its-witness`; that pin stands.
- **`revalue_corpus::revalue_heat_sink_fins`**: re-blessed on main by GREEN lane C's PR 11976 while this round ran, which reads its 21 steps as read since BYPIECE's PR 11074 and has the row owe F73's 19 alone. This round's bisect at the default ε put the step from green to red at BOXFINISH's PR 11155 (`f070351d4f1`; green at `c77d42a4c02`); the re-blessed row passes either way, so nothing more is done here.

None of it traces to nearpoint.
