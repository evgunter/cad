---
id: a-curved-wall-whose-first-row-strays-by-less-than-eps-reads-a-crease
kind: issue
title: A curved wall whose first row of control points alone strays by less than ε reads a crease beside a face it is within ε of touching
status: closed
opened: 2026-12-24
priority: P2
cost: M
closed: 2026-12-28
branch: restfront/shorter-run
---

**The class is wrong.** Let a wall of degree 2 or 3 across an edge touch a plane, and move its first row of control points alone by 0.9 ε, the wall right again 1 mm further in. It parts from the plane by less than ε everywhere, so the two touch. Main reads a crease, 180 ε at degree 2 and 270 ε at degree 3, at the sample points and over the whole edge, at ε 1e-9 and a reach of 0.1 m. The rule it breaks is C7's in `crates/geom-brep/README.md`: at a crease the faces part past the band.

**Why.** The angle is right: the wall does leave the edge at `2δ/h` or `3δ/h`. It is levered over the whole reach, though the wall bends back within its first millimetre.

**What cures it.** PR 10099's meter, which reads how far the faces part before the bend turns them back: 0.9 ε at degree 2 and 0.675 ε at degree 3 (run with that meter on `boxfinish/a-wall-is-compared-with-its-edge`, PR 10036). There the whole-edge reader still takes a crossing at the longer arm, and refuses the edge.

**The row.** `a_stray_first_row_reads_a_crease` in `crates/geom-brep/src/edge_wedge.rs` pins the crease as it reads, and turns with the cure.

At degree 1 across there is no bend to count, and that case is `a-ripple-within-eps-across-a-short-first-span-reads-as-a-lean`'s.
