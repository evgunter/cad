---
id: two-arcs-that-a-file-states-on-splines-of-their-own-do-not-join
kind: issue
title: two arcs of one section that a file states on splines of their own do not join, so a read-back body refuses where its seam comes off
status: open
priority: P1
cost: M
opened: 2026-12-26
---

A vertex that a seam alone made is joined away when the seam comes off
(`Body::join_edges_within`). Two arcs of a marched section that the kernel
stated share one statement, and the join runs one on over the other. In a body
read back from STEP each arc is a clamped spline of its own that ends at the
vertex, so neither runs on (`joined_spec`, `Piece::spans`), and the join refuses
`JoinCarrierUnsupported`, `Nurbs`, not closed
(`crates/topo/src/boolean/edge_join.rs`). Some files' arcs do run on past their
ends, and join. Any operation that takes a seam off can meet this.

**The body.** A run of radius 10 mm, 60 mm long, its seam turned
`asin 0.595`, united with a branch of 6 mm at right angles, its seam turned
0.3 rad; written with `step_export` and read with `import_step`. Shelled by
0.5 mm the run's seam leaves the loop, comes off, and the shell refuses
`ReplaceFaceError::Join { CarrierUnsupported { Nurbs, closed: false } }`. The body
as it was made shells. Row: `step-import`
`a_read_back_body_whose_seam_slides_shells::a_read_back_seam_that_leaves_the_loop_refuses_its_join`,
which turns when this is built.

**Where the join leaves the vertex instead.** At other pairs of arcs the join
passes the vertex over and refuses nothing. The offset then places it on the moved
section by the old edge's direction there, which says nothing of the walls, and
on a long thin loop it slides past a real corner. A run of 10 mm, its seam
turned 0.1 rad, less a hole of 1.5 mm at 25°, its seam turned 0.6 rad, shelled by
0.5 mm refuses so when it is read back: `CutNotLaid`, `CutTrouble::ArcsUnjoined` (row
`read_back_seams_that_pass_on_a_slanted_loop_refuse_by_the_cut`). The body as it
was made shells. A drilled run and a tee whose seams slide shell read back too,
the vertex left in place until the moved walls' one section joins it.

**An idea, not tried.** Both arcs lie on the section of the same two surfaces.
The offset door already derives such an edge again from its surfaces
(`replace_face::derive_edge`): an arc derived so, on the walls moved by nothing,
runs on past its ends. The join could state the two arcs on that one section
before it joins them. Done at the join it serves every caller.
