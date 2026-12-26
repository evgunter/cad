---
id: main-red-a-pin-in-a-bore-and-a-tilted-cut-on-a-later-aim
kind: issue
title: Main is red on two slow editor-core rows that no row names: a pin in a bore decides coincidences, and a tilted cut certifies fewer leaves than pinned
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by a BORDERS lane while it told its own reds from main's (PR 11356). Both rows
are red on main at `e6724dfbe5`, at the default ε, in a local build at opt-level 1.
The PR gate leaves them out, as slow rows.

| Row (`editor-core::all`) | What it reads |
|---|---|
| `coincidence_door::a_pin_in_a_bore_is_a_contact_the_census_cannot_look_at` (`coincidence_door.rs:2984`) | "no node decides a coincidence" expects none for `pin_in_bore`, and there are some |
| `a_tilted_cut_read_on_a_later_aim_certifies_whole::a_tilted_cut_read_on_a_later_aim_certifies_with_the_door_shut_or_open` (line 241) | with the door shut, at ±0.2: 16 certified and 15 splits, where the row pins 18 and 17 |

Not bisected. The second may share the cause of
`main-red-three-tilted-cut-rows-and-two-revalue-rows-moved-on-12-24`, which I have not
checked.
