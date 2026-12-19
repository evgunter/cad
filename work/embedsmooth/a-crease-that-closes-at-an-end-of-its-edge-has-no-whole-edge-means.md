---
id: a-crease-that-closes-at-an-end-of-its-edge-has-no-whole-edge-means
kind: issue
title: A crease whose sine closes flat at an end vertex (the fillet mitre) has no whole-edge means
status: closed
opened: 2026-12-17
closed: 2026-12-19
priority: P1
cost: M
---

Filed by the contact-reader lane (PR 9514, 2026-12-17). Closed by PR
9514, after Ev answered question 4 on PR 9374 ("this sounds good").

## Finding

C7 established a crease over a whole edge only where the dihedral's
sine is bounded away from zero along all of it. The fillet mitre
between two equal cylinders has a sine that falls to zero at the corner
where the top face is tangent to both (`sin φ·√(1 + cos²φ)`, linear in
the angle), so no piece of the reader's cover touching that corner was
decided, and the edge stayed at `WedgeRung::Span`.

The spindle rows first filed here (the lemon and football rims, the
latitude joins, `a_thin_lemon_meshes_at_its_poles`) were not closing
creases: a spindle had no normal field, and the quartic's gradient
vanishes at the poles while the dihedral does not. They are read by the
spindle's normal field (`crates/geom-brep/src/contact.rs`, `Field`).

## Resolution

C7 (`crates/geom-brep/README.md`, the open-cell paragraph) reads an
edge as an open cell: where the sine reaches the band at an end, that
end is read one order down. `contact::end_read` concedes the end's
lower orders within the band and decides the first order not zero (one
or two) on the end piece's Bernstein coefficients, with the crease's
sign. The edge then reads its crease whether its faces close flat or
folded at that vertex: a folded closing is the vertex's tie, which the
vertex's link reads one order down (`crates/topo/README.md`, the lens
paragraph; the node lens's pencil rows in `topo::clearance`). Pinned by
`edge_wedge::tests::a_fillet_mitre_closes_flat_at_its_corner`, both
ways round.
