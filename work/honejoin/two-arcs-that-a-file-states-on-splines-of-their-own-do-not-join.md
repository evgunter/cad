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

**What the shell does now.** A move takes a cut off only where it refuses on it,
and where taking one off leaves such a vertex it takes off the cut that passed
it in its place (`replace_face::offset_charts_staged`). So a tee and a drilled
run whose seams slide shell read back, and what is left is a body where neither
cut leaves arcs that join. The offset then places the vertex on the moved
section by the old edge's direction there, which says nothing of the walls, and
on a long thin loop it slides past a real corner.

**The body.** A rod of radius 10 mm over `|z| ≤ 30`, in five arcs from 30.0249°,
less a through hole of radius 5.8302 in four arcs from 47.7959°, its axis at
246.8163° from `x` and 1.3065 off the rod's, shelled by 0.3899: read back from STEP it
refuses `CutNotLaid`, `CutTrouble::ArcsUnjoined`, and as it was made it shells to its
volume. Row: `step-import`
`a_read_back_body_whose_seam_slides_shells::a_read_back_rod_whose_arcs_do_not_join_refuses_by_the_cut`,
which turns when this is built. With the hole's arcs from −47.7959° it refuses alike,
and from 87.2041° or 92.7959°, or with the axis off to the other side, it shells.

It is one of the bodies that a review drew at random: 22 with every crossing at a
right angle to the rod refused so read back. Twelve of those were run as they were
made too, and nine shelled. All but one have an outline of three to six arcs, and most
a crossing whose axis is off the rod's: one hole, two crossings on three arcs, a
collar. The other 21 have not been run since PR 12102, which changed how an arc of a
moved loop is told from its neighbours.

**Two bodies that refused and shell now**, read back, to their volume and with each
loop of the cavity whole: a run of radius 10 mm, its seam turned 0.1 rad, less a hole of
1.5 mm, its seam turned 0.6 rad, at 25° shelled by 0.5 mm and at 60° by 2.5 mm
(`read_back_seams_that_pass_on_a_slanted_loop_shell`). Why the
move no longer refuses on them is not traced.

**An idea, not tried.** Both arcs lie on the section of the same two surfaces.
The offset door already derives such an edge again from its surfaces
(`replace_face::derive_edge`): an arc derived so, on the walls moved by nothing,
runs on past its ends. The join could state the two arcs on that one section
before it joins them. Done at the join it serves every caller.
