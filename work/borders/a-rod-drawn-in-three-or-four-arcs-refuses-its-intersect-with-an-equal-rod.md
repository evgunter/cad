---
id: a-rod-drawn-in-three-or-four-arcs-refuses-its-intersect-with-an-equal-rod
kind: issue
title: A rod whose circle is drawn in three or four arcs refuses its names where an equal rod crosses it
status: open
opened: 2026-12-29
priority: P1
cost: M
---

**Measured** on the branch that closes `two-equal-rods-that-cross-square-refuse-their-intersect-as-a-kernel-bug`, ε 1e-9.
Two rods of radius 0.6 along z and y are intersected. The section of the z rod is a `CircleSplit` in `n` arcs, the
first starting at the rod's turn. Both orders of the operands answer alike.

| `n` | names, at turns (z rod, y rod) | refuses |
|---|---|---|
| 2 | 0,0; 0,45; 45,0; 45,45 | |
| 3 | 0,45 | 0,0; 45,0; 45,45 |
| 4 | 0,0; 0,45 | 45,0; 45,45 |

The intersect itself is right. Asked of the kernel below the naming, all twelve poses build in both orders with the
volume 16/3·r³, 1.152. Only the names are missing.

**The words.** At 0,0 and 45,0:

> name emission failed: no naming rule covers this construction; the recipe and its result are sound: seam vertex 18v1
> lies on one edge line meeting several faces across it and no seam. There is no way through yet

The vertex is a point where the walls touch: with three arcs at 0,0 it is (-0.6, 0, 1), where the z rod has no edge. At
45,45 it is the name of a merged face, over pieces 0, 1 and 2 of the circle, that "cites faces of several parents, so it
names no one face". Without that branch every one of these poses refuses for the second reason, and so does three arcs
at 0,45, which has names with it.

**The cause of the first reason, read from the code and not traced.** The z rod's wall is two faces of the result, one on
each side of the y rod, and both reach each touch point. Each is merged of the arcs that it spans. A circle in two halves
always splits alike between the two, so both faces have one name. Three arcs at 0,0 do not: arcs 0 and 1 on one side, 1
and 2 on the other. At a point where only an edge of the y rod touches, the vertex is that edge's crossing with *one*
face (`Flush::meeting`, `crates/editor-core/src/names/emit_union.rs`), and there are two across it. This fits every pose
of the table that refuses for that reason.

**The cause of the second is not known.** A face name that lists arcs which two faces of the result share is not one
face's (`Parents::cited`, the same file), but three arcs at 0,45 share an arc between two faces too, and have names.

Whether rods of two radii do the same was not looked at.

## The question

Two faces of one cylinder meet the edge at one point. Which of them does the crossing cite: the cylinder's faces there
as a set, or neither?

## Done when

Each pose of the table names in both orders, or the row says why one cannot.
