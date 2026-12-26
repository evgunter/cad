---
id: a-line-meets-a-screw-wall-in-its-flat-section
kind: unit
title: A line meets a screw wall in its flat section, and does not search every turn
status: parked
opened: 2026-12-24
parent: a-thread-cannot-be-authored
priority: P1
cost: M
blocked_on: [a-section-sweeps-along-a-screw]
---

A ray near the axis visits every turn (about 1,770 cells at 20 turns), and
the prototype gave up a skimming ray early for another; without that, one die
took 12 s. This is most of what still grows with the number of turns.

**It is worst at a coarse tolerance.** The side at infinity
(`crates/topo/src/side_reader.rs`, the aimed rays) reads every wall by
`geom_brep`'s `line_patch`, cell by cell. An M6 x 1 rod builds in 0.45 s
at 20 turns and 0.9 s at 40 at ε = 1e-9, but in about 2 s and 20 s at
ε = 1e-6, where a profile puts 98 % of the time in that read: the ray at
the rod's end is 10° off the axis, so past about 17 turns it leaves
through the thread and runs along its flanks. Aiming at a wall first is
no cure (tried: 0.9 s at one turn at 1e-6). An aimed ray's side is decided
by its first crossings, and a crossing is certain at the point it is aimed
at, so nothing past that point can change the answer: a read that stops
there would cost a long rod what a short one does, for any body.

**A ray through many turns exhausts its search**: `topo::point_in_solid` on a
40-turn spring (r 5 mm, climb 2 mm, a 1 mm square) refuses after 2.9 s at
ε = 1e-9, and at ε = 1.37e-12 ten turns are enough. A point straight out from
the axis past every face is read without a ray
(`topo::solid_contain::past_a_screws_faces`). A point between the root and the
crest still needs one, and so does one 20 nm past the crest.

This reader reports through `geom::surfaces::screw`'s guard as "a point
against a solid", and the screw's tests allow that one name
(`none_but_a_ray` in `crates/sweep/tests/sections_swept_along_a_screw.rs`):
drop the exception with the search.

**Review: single, full; letter M.**
