---
id: a-post-in-band-of-its-holes-wall-row-is-red-on-main
kind: issue
title: main red: the row of a post beside its hole's wall reads no answer where the post stands clear
status: open
opened: 2026-12-25
priority: P1
cost: L
---

Found by `atrest/undecided-pair-off-the-overlap` (PR 11075) when it merged
main at `8ab2b68630c`.

`topo::all a_gap_in_band_is_not_shown_apart::a_post_in_band_of_its_holes_wall_is_not_shown_apart`
fails at the default tolerance on main's own `geom` and `topo`, at the last
assertion (`crates/topo/tests/a_gap_in_band_is_not_shown_apart.rs:69`): the
post 20ε clear of the wall should leave two `Positive` answers of
`OneCarrierRead::Apart` on the record, and leaves none. Its poses in the
band pass.

The bodies are prisms, so no curved face is in it. The row is on the slow
list, so no gate ran it on a PR that did not edit it. Which merge turned it
is not looked for. Either the union now parts the caps before it asks the
question, and the row's premise has gone, or the question has stopped being
answered where it should be.
