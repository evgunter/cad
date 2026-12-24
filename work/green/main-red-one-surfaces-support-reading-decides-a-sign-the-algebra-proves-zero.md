---
id: main-red-one-surfaces-support-reading-decides-a-sign-the-algebra-proves-zero
kind: issue
title: Main red (slow set): OneNetRead::Support reads a sign on an arc loft where the algebra proves zero
status: open
opened: 2026-12-24
priority: P2
cost: E
---


`sweep`'s
`mass_props_are_thread_count_invariant::the_session_blocks_bodies_contradict_nothing`
(slow set) is red on main at `b0588a4fa6`:

    sym_arc_loft mass_properties: the two channels contradict: Report {
    checked: 6513, .. contradictions: [Contradiction { index: 5235,
    predicate: "geom_brep::OneNetRead::Support", sign: Negative,
    event: Rounded, rung: Early, attempt: 0 }, ..

Every contradiction printed is on that predicate: a definite sign read off
the numbers, on a node that the tier's algebra shows to be zero.

It passed in hosted run 51522153097 (`fb96e7c9d7`). The predicate came to
main in PR 10428 (`59c97ec4fa`, SECTARMS). Main on either side of that merge
was not run.

## Where to look

`crates/geom-brep/src/one_net.rs`, `positive`, decides
`choose(OneNetRead::Support, ..)`. Two of its callers ask it of a difference
that can be exactly zero, `named - along` and `bound - length * half`. That
is by reading and not traced. If the pick is free there, so that either
answer is right, it should not be read as a decision; if not, the reading is
wrong by a rounding.
