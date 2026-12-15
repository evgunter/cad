---
id: main-red-an-hourglass-touching-at-its-apex-refuses-class-unheld-on-its-cone
kind: issue
title: main red: a_cone_apex_meets_a_vertex::an_hourglass_touches_at_the_apex_alone refuses ClassUnheld (Unread NoBound(Cone)) on its turned-over union
status: open
opened: 2026-12-13
priority: P2
cost: M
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
