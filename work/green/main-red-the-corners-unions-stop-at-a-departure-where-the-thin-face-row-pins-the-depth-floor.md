---
id: main-red-the-corners-unions-stop-at-a-departure-where-the-thin-face-row-pins-the-depth-floor
kind: issue
title: Main red (slow set): the thin-face corner row reads Uncertified Departure where it pins the depth floor on both unions
status: open
opened: 2026-12-23
---


`topo` `a_thin_faces_middle_is_read_as_its_strip::the_corners_bodies_read_their_thin_faces_middles_just_under_its_offer`
(slow set, `crates/topo/tests/a_thin_faces_middle_is_read_as_its_strip.rs:125`)
fails on clean main `119f8cd08f`, in a worktree of its own
(`cargo test -p topo --test all -- --exact <the row>`, ε unset). Found by
LEVER's gathered-tie lane, whose head reads the same to the character.

Of the six asks at ε = 8.9991e-12 four read as pinned (`Embedded`). The two
unions' 12-face solids move, on the pair pinned:

| ask | pinned | reads |
|---|---|---|
| `A ∪ B` | `Depth`, `1v1`/`7v7` | `Uncertified { 1v1, 7v7, shared: Vertex(21v1), arm: Departure }` |
| `B ∪ A` | `Depth`, `2v1`/`9v5` | `Uncertified { 2v1, 9v5, shared: Vertex(21v1), arm: Departure }` |

Both are still refusals, so no body changes its answer; the row pins the
name on purpose. The pair is
`work/embedwalk/two-plane-faces-converging-on-the-lying-pyramids-corner-reach-the-depth-floor.md`'s
second instance.

**Owed.** Name the merge that moved the stop, then re-take the pin with that
cause, or fix it. Not traced here.
