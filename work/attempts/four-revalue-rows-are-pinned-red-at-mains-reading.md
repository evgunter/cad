---
id: four-revalue-rows-are-pinned-red-at-mains-reading
kind: issue
title: Four revalue rows are pinned red at main's reading: boss_union's two, plate_param's to its parting, and cut_cylinder
status: open
opened: 2026-12-28
priority: P2
cost: M
---


Four slow rows of `editor-core`'s `revalue_corpus`
(`crates/editor-core/tests/revalue_corpus.rs`) are pinned red, at every ε
row, on the first assertion that each fails on main `070f3ba4009`
(2026-12-28, a local box). GREEN pinned them (lane C, round 13) from
`work/green/main-red-five-revalue-rows-and-a-lifted-stop-on-12-26.md` and
`work/green/main-red-two-revalue-rows-count-other-steps-since-10657s-pins.md`,
both closed into this row. ATTEMPTS claimed these pins on 2026-12-25, to take
them again on main's tip at the three ε, so the row is ATTEMPTS's.

Read on main, each at the three ε (1e-9, 1e-6, 1.37e-12). In none is
anything laundered, drifted or escalated.

| row | where it stops | what main reads | what moved it |
|---|---|---|---|
| `revalue_boss_union` | it compares under `Move::Apart`, pinned `InStep` | 5,603 choices compared, none past a parting; left unread F54 18 / 19 / 28 and `topo::ShellWitnessRead::Side` 161 / 159 / 157 (at 1e-9 / 1e-6 / least), pinned F54 54 / 59 / 52 | ATTEMPTS PR 10503 (bisected, `a2fb4141477`), for the better by SCALAR's reading |
| `revalue_boss_union_apart_to_its_parting` | its four counts | [5603, 3624, 5359 + 179 unread, 0] at 1e-9, pinned [2480, 3926, 3014, 3915]: the document no longer parts, so this row has no parting left to hold | PR 10503, then the counts move by tens at other merges |
| `revalue_plate_param_apart_to_its_parting` | its four counts | [3717, 6606, 2686, 2624] at every ε, pinned [3897, 7298, 2610, 2477]; margins moved 2,563 / 2,547 / 2,561, under the floors 2,743 / 2,727 / 2,734; `profile::Gate::SegmentsMeet` leaves none unread where 10 are pinned | ATTEMPTS PR 10504 (bisected, `3ce352c8986`), then BOXFINISH PR 11208 and others |
| `revalue_cut_cylinder` | what is left unread | F54 0 unread (2 at 1e-6 and least) and 72 opaque, pinned 308 opaque; F94 18 opaque, pinned 0; `SideAtInfinityRead::Side` none, pinned 10 / 0 / 13 unread and 46 opaque | SECT PR 10902 (bisected 2026-12-25), then other merges, not bisected |

Two of them leave fewer margins moved than their floors ask
(`plate_param`'s), or more steps unread or opaque than they did
(`boss_union`'s 161 under `ShellWitnessRead`, `cut_cylinder`'s F94), which is
where a laundering would show. So each pin is to be set again only after the
steps on the two sides of its move are compared, as the rows above asked.

`boss_union`'s and `plate_param`'s counts fall again with RESTFRONT PR 10868:
the certificate of a line between two planes no longer reads how they meet
(`geom_brep::WedgeRead::Arm`, `WedgeRead::Wedge`, `ContactRead::Crossing`), and
that of a row of two analytic walls does not either. It moves no answer. A pin
taken on main before it does not hold after it.

## Done when

Each of the four holds a pin taken on main at the three ε with the sentence
that says why it moved, or is retired where its document no longer parts
(`boss_union`'s row to its parting), and its `pinned_red` wrapper comes off.

`RUST_MIN_STACK=8388608 cargo nextest run --profile ci -p editor-core --ignore-default-filter -E 'test(=revalue_corpus::revalue_boss_union) + test(=revalue_corpus::revalue_boss_union_apart_to_its_parting) + test(=revalue_corpus::revalue_plate_param_apart_to_its_parting) + test(=revalue_corpus::revalue_cut_cylinder)'`
