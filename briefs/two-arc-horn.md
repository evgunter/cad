# Lane `two-arc-horn` (EMBEDCORNER, 2026-12-26)

Common terms: `briefs/duet-common-1226.md` on this branch. Read it first; it binds.

**Your row:** P1 `work/embedcorner/a-plane-horn-of-two-arcs-is-read-by-no-corner.md`, the whole body.

**What to make true.** A plane face's horn of two arcs (two curves leaving a vertex along one ray, the face between
them) is read as a corner, taking tier 3's tie between the two arcs for the side, by the same argument as
`horn_graph` and `present_plane_corner`'s horn (both in `crates/topo/src/injective.rs`), with the straight side
replaced by the other arc, whose own bend the reading must take into account. Both shapes in the row: one arc shared
(the `curve_onward` `Structural` exit), and the vertex shared alone (`beside_curve`'s unread corner).

**The witnesses refuse only on the gate.** The four slow tests of `crates/sweep/tests/rim_star_nodes.rs` named in
the row pass on main and refuse at rest on `embedgate/gate`. Measure them on main merged with `origin/embedgate/gate`
in a MEASUREMENT ONLY branch (`embedcorner/two-arc-horn-measure`), with `probe.yml` (they are slow; start with
`the_steep_foot_off_the_node_answers_by_operand_order`). The corners log is
`probes/landing-census/raw/capcorners.tsv` on `embedgate/landing-census`.

**Settle first** (the row's "Not settled"): whether the unread corners are horns (the face between the arcs, angle
0) or their complements (the face all round them, 360). Read the face's side at the vertex, not the tangent angle.
If they are complements, the reading wanted differs; say which you built and why.

**What the fix must not do.** Certify a horn whose arcs cross inside the cell, or whose tie is not kept; a horn
whose arcs part only past second order (equal curvature) refuses as it does today. Your body rows are unit rows in
`crates/topo` built with the arcs tangent inside one another at the vertex (radii in ratio about 2 and about 1.001),
in the program's poses, at both scalars; and the gate's four tests, as measured on the merged branch, in the PR body.
`rim_star_nodes.rs` is EMBEDGATE's file: change it only to add a row, and announce the seam.

**Review tier: single, FULL** (letter M, logged): number the claims a reviewer should try to falsify.
