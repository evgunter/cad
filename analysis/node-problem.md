# The problem

An edge of a boolean's result can run along a spline wall's own boundary
row, with that wall tangent to the other face at one end of the edge and
crossing it at a small angle everywhere else. Klein wall 3 in the demos
is one: a quarter of a cylinder's rim, radius 0.225, where a loft wall
meets the cylinder at about 1.2 degrees at one end and at zero at the
other. The end is a node of the pair (a point where the residual of the
wall in the other surface, and its gradient, are both zero).

At rest the edge owes its certificate (`crates/geom-brep/README.md`, C2).
Beside the node, limb 3's side arm must put every solution in its window
within eps of the side. It bounds that distance by the largest residual
on the row over the residual's slope across the row
(`side_stretch`, `side_cover` in `crates/geom-brep/src/ssi/boundary.rs`).

Measured at 60 digits on the fixtures (cylinder, sphere, cone; slopes
2e-2 and 0.2 at the steep end; at rest, turned, and shifted by 2 m):

- the row as stored in f64 stands 1e-17 to 7e-17 m off the partner,
  nearly constant beside the node;
- the slope across the row falls to zero at the node, at first order;
- so the exact intersection of the stored surfaces leaves the row beside
  the node: at eps = 1e-12 and slope 2e-2 by up to 12 eps at parameter
  4e-4 of the edge, and by 3.9 eps at 1.2e-3.

The edge is then refused, `TubeNotOneArc`, at eps 1e-12; at 1e-6 and 1e-9
it certifies. Every point of the edge is within 1e-16 m of both surfaces.

C2 says the box's solutions lie within eps of the side. Beside this node
that is false of the stored data, so no arithmetic can prove it.

**What needs deciding:** what an edge's certificate should claim beside a
point where its two surfaces are tangent, and how that claim is read; and
what that means for C2's text and for what topology relies on it for.

Rules that meet here, all in force:
- `docs/DESIGN.md`: [coincidence] (D4), [simple.conditioned], the
  tolerance clauses; the kernel's bar is sound up to eps, or a typed
  refusal;
- `crates/geom-brep/README.md`: C2 (limbs 1 to 3, the side arm, the node
  end), C3's boundary pass, C5's nodes and touches;
- Ev's answers on PR 9337 (a side within eps of the partner is Zero, by
  distance and never by sign; a rim certified as a structural edge) and
  PR 5933.

Fixtures: `crates/geom-brep/src/pair_section/spline_implicit/rim_rows.rs`
on branch `sectarms/nurbs-cone-arm-3`; the node's reading is
`ssi::node::node_end` there.


## Added 05:57Z, 2026-12-23: a measurement, sent to all three designers alike

With the whole wall of the cylinder fixture (slope 2e-2, eps 1e-9, tangent
at the start) moved by a constant c along the partner's normal: for c from
+1e-6 eps to +0.5 eps today's certificate certifies (the box reads clear of
the partner, and the exact section lies past the wall's side); for
c = -1e-3 eps and -1e-2 eps it refuses `TubeNotOneArc` (the exact section is
on the wall, about 2.2 eps off the row at 1 cm from the node and 22 eps at
1 mm, for -1e-3 eps). So at a tangent end the verdict turns on the sign of
an offset far below eps, at 1e-9 as well as 1e-12.
