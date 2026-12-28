---
id: a-face-that-falls-apart-where-its-loop-touches-itself-passes-the-gate
kind: issue
title: A planar face that falls apart where its one loop touches itself passes the gate with the touch's record
status: open
opened: 2026-12-28
priority: P1
cost: M
---

A face is one region (`crates/topo/README.md`). Two loops of a face that meet are refused. One loop that touches itself
is handed to the gate, which asks only that a record names the touch. Where the loop falls apart there into two that
each bound a region, the face is two, and it passes.

**How it is reached.** A boolean divides such a planar face (`crates/topo/src/boolean/loop_touch.rs`), and leaves the
touch as it stands where it reads no answer: a curved face, a turn in the band or with no reader, several corners of
which no two are read to overlap. There the face goes out as one.

**Measured** (review of PR 11960): with the division of a ring that closes round a piece of its face switched off, a bar
with one prong that touches another bar, the two joined by an arm, on a plate comes back valid with 18 faces, its
floor one face of two regions. Before the division was there, a boolean gave the same. No document is known that comes
to one of the readings that leave the touch.

A reader that takes a face as one region (a region door, a mesh, a name) is told so of two.

**Done when** tier 3, or the gate, refuses a loop with a touch at which it falls apart into two that turn as the face's
outline does, or undecided where a turn is in the band, and a row holds a body built by hand to it.
