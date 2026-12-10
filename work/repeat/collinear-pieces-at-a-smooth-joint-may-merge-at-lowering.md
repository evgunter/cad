---
id: collinear-pieces-at-a-smooth-joint-may-merge-at-lowering
kind: issue
title: Whether two pieces on one carrier meeting at a smooth joint become one edge at lowering (the seam fillet's straight, continuing straights)
status: open
opened: 2026-12-08
priority: P2
cost: M
---


From `[ev]` PR 8631 (Ev, 2026-12-08). The seam fillet `fillet(…, Line::along(Start))` no longer retrims the loop's first piece. It draws its own straight to the entry vertex, so a fully rounded loop has one extra vertex mid-side at the seam, with a smooth joint between two straights on one line. A swept wall then has an extra edge on that face.

The lowering already makes two arcs on one circle one curve (PATHS §4 item 4). The question is whether it does the same for straights on one line that meet at a smooth joint, and more generally for any continuing pieces. 8631 moved "which pieces continue one another" to the whole-loop lowering after the close; its one reader today is `ProfilePartition::add_loop`. Merging would map two pieces to one edge, so it touches naming (N1, the names README), selections, and what a swept face's edges are.

A `design` question: weigh it with two designers, then put it to Ev. It does not block the build unit `the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to`, which states the vertex and leaves merging out.
