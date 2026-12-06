RECTANGLE-MEASURE follow-up 3 addendum (thin torus), pushed at 93acc026d7: measure/rectangle-lanes/thin-torus.md. All figures measured (debug build).

**The cause is confirmed: the flat-centroid fold read misreads this torus.**
- The body is extreme_torus (R 10, r 0.05). Tiers 1–3 are all ok, and it is built by the public revolve.
- The misread is on face 4v1 only, one of the two half-tube faces.

1. **Chart lane, first build, face 4v1.** At δ 3, 1.4, 0.7 and 0.35, every triangle reads folded under the shipped read (a) (64, 72, 104 and 144 triangles), and none reads folded under (b), the normal at the surface image of the triangle's chart centroid. Every triangle read (a) calls folded has its flat centroid's foot outside its own v span. The converse fails: on face 3v1 half the triangles' feet leave their v span and none reads folded. So "read folded" is a strict subset of "the foot left the patch", not the same thing.
2. **Curved lane's triangles of the same face, read (a).** All are read inward at δ 3, 1.4, 0.7 and 0.35. At 0.18, 100 of 200 are; at 0.09, none. Under (b), none at any δ. Face 3v1 has 0 under both reads.
3. **Chart lane with read (b)** (CAD_MEASURE_FOLD_READ=chart): face 4v1 takes 64, 72, 104, 144, 200 and 280 triangles at δ 3, 1.4, 0.7, 0.35, 0.18 and 0.09, equal to the curved lane at every δ. δ 3 and 1.4 mesh instead of refusing FoldedTriangle. Under read (a) the chart lane gave FoldedTriangle, FoldedTriangle, 642, 1092, 492 and 280.
4. **The join's held** makes the same flat-centroid read (join.rs held, about line 500). On this body the curved meshes, whose face-4v1 triangles all read inward under it, pass. So held either did not run on them or did not refuse them. Not measured which.

Going on to follow-up 3's probes 1–4.
