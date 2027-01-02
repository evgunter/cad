---
id: a-line-meets-a-screw-wall-in-its-flat-section
kind: unit
title: A line meets a screw wall in its flat section, and does not search every turn
status: closed
opened: 2026-12-24
closed: 2026-12-26
parent: a-thread-cannot-be-authored
priority: P1
cost: M
branch: newverbs/screw-line
pr: 10761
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

**What it does.** `geom`'s `ScrewNet::near_line` lists the parts of a wall
that a line may come near, from the section and the turn, and `line_patch`
walks those alone. A wall whose section does not answer is walked whole and
reported to `geom::surfaces::screw`'s guard.

**What still reads every turn.** A point against a solid lists every cell
of a spline face, to place a ray's crossings against its trim
(`crates/topo/src/solid_contain.rs`), and reports that as "a point against a
solid", so the screw's tests still allow that one name (`none_but_a_ray` in
`crates/sweep/tests/sections_swept_along_a_screw.rs`). A point straight out
from the axis past every face is read without a ray
(`topo::solid_contain::past_a_screws_faces`). A line that skims a
crest is `a-line-that-skims-a-threads-crest-is-read-turn-by-turn`.

**Review: single, full; letter M.**
