---
id: main-red-an-hourglass-touching-at-its-apex-refuses-class-unheld-on-its-cone
kind: issue
title: main red: a_cone_apex_meets_a_vertex::an_hourglass_touches_at_the_apex_alone refuses ClassUnheld (Unread NoBound(Cone)) on its turned-over union
status: closed
opened: 2026-12-13
priority: P2
cost: M
closed: 2026-12-29
pr: 12201
---


## Finding

Found by EMBED's `embed/widths-as-signs` while measuring sweep's
embedding modules (slow set, default ε, test profile at opt 1, this
box). `crates/sweep/tests/a_cone_apex_meets_a_vertex.rs`,
`an_hourglass_touches_at_the_apex_alone`, fails on main `c92f4d1355`
and on that branch's merged head `361d457763` alike:

```text
panicked at crates/sweep/tests/a_cone_apex_meets_a_vertex.rs:160:23:
30° against 30° turned over, tilted 0, tipped, a ∪ b: ClassUnheld { refusal: ClassUnheld { kept: FaceKey(2v1), cell: Face(FaceKey(1v3)), reading: Unread(NoBound(Cone)) } }
```

The refusal is the union's own (a class reading with no bound on the
cone), before any embedding question; that branch's change is not on
its path. No row in `work/` names the test. Not traced; not re-run on a
hosted runner.

## 2026-12-29 — the two halves of a double cone are two carriers (HONEONE, PR 12201)

`geom_brep::carrier_eq` read a cone's axis as a line, so the hourglass's two walls, one on each half, were one carrier, and the union asked for one surface to hold both. No bound holds a face of one half to the other, which is the refusal above. The ladder now reads the axis as a direction, the two are apart, and the section between them is the touch at the apex. The row passes at the default ε (run 52552423323).
