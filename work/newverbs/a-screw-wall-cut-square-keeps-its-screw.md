---
id: a-screw-wall-cut-square-keeps-its-screw
kind: unit
title: A screw wall cut square to its axis keeps its screw, so a tap and a die cut in about a second
status: closed
opened: 2026-12-24
closed: 2026-12-27
parent: a-thread-cannot-be-authored
priority: P0
cost: H
branch: newverbs/screw-cut-square-clean
pr: 11799
---

A boolean between a body with screw walls and one with planes square to the
axis: a tap through a plate, a ring less a tap (a die), a bar less a die,
and a plain bar joined on a thread's end. Each cut wall keeps its screw and
the statement of its rims, though the cut gives it a new surface slot. An
operand's fitted wall is read as its fit
(`crates/geom-brep/README.md` C5), so no new rule is needed to let it in.

From the prototype: a wall edge out of the thread's reach has to be
dismissed before it is read against the wall, or a long die refuses at most
start angles. **Test at 20 turns and at many start angles**, since 5 turns
and one angle hid that. Target: 0.9 s to cut and 0.4 s to finish at 20
turns of M6, and 1.2 s and 0.7 s for the die.

**Review: dual, letter H.**
