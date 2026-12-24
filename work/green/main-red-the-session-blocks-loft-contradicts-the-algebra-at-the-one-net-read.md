---
id: main-red-the-session-blocks-loft-contradicts-the-algebra-at-the-one-net-read
kind: issue
title: Main red (slow set): the_session_blocks_bodies_contradict_nothing reads 24 signs on a loft where the algebra proves zero
status: open
opened: 2026-12-24
priority: P2
cost: M
---

`sweep` `tests/mass_props_are_thread_count_invariant.rs`
`the_session_blocks_bodies_contradict_nothing` (a slow-set row) is red on
a clean `origin/main` at `3443ff2ea5b`, measured 2026-12-24 at the default
ε. It passed in that morning's nightly (51517239357).

`sym_arc_loft`, read through `mass_properties`, reports 24
contradictions, all `geom_brep::OneNetRead::Support`: a sign decided on a
rounded value at a node where the algebra or a registration proves zero.

`work/sectarms/log.md` (2026-12-24 12:13Z) has the same reading and takes
it as PR 10428's, given to PR 10511's lane. `OneNetRead::Support` came
with `7e9e4618065`. This row was not bisected.

Owed: the sign read where the zero is proved, or the reason why the
instrument is wrong to ask it there.
