---
id: an-undercut-thread-at-a-coarse-delta-meshes-to-a-surface-that-crosses-itself
kind: issue
title: An undercut thread's mesh at a coarse tolerance is closed and within it, but crosses itself
status: open
opened: 2026-12-27
priority: P2
cost: M
---

An undercut thread that climbs 200 mm on a radius of 5 mm, at δ 1 mm, meshes to
a closed surface within 0.49 δ of the thread that **crosses itself**. It bounds
no region, and an STL writer that checks for that refuses it. On its fit's chart
the same thread took 7,244 triangles, which did bound one. At δ 0.1 mm the
leaning mesh is good.

δ promises how far a mesh is from its surface, and not that two walls nearer
than δ stay apart, so no promise is broken. `crates/mesh/src/lens.rs` looks for
points of one face past its own chords, and nothing looks between two faces.
What is to be decided is whether `tessellate` should refuse or refine such a
body, or leave it to whoever writes the file, who then owes a message that says
to ask for a finer δ.

Found by the review of PR 11924. The probes are on
`newverbs/review-thread-mesh-kqwzdp-probes`.
