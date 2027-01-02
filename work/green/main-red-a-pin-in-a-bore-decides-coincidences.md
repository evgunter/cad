---
id: main-red-a-pin-in-a-bore-decides-coincidences
kind: issue
title: Main is red on a slow editor-core row that no row names: a pin in a bore decides coincidences where the row expects none
status: open
opened: 2026-12-26
priority: P2
cost: M
---

`coincidence_door::a_pin_in_a_bore_is_a_contact_the_census_cannot_look_at`
(`crates/editor-core/tests/coincidence_door.rs:2984`, in `editor-core::all`) is red on
main at `e6724dfbe5`, at the default ε: "no node decides a coincidence" expects none for
`pin_in_bore`, and there are some. The PR gate leaves it out, as a slow row.

Found by a BORDERS lane while it told its own reds from main's (PR 11356), whose
reviewer reads it red on main too. Not bisected.
