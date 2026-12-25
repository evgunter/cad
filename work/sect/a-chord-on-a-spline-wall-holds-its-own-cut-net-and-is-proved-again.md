---
id: a-chord-on-a-spline-wall-holds-its-own-cut-net-and-is-proved-again
kind: issue
title: A chord on a spline wall stores a net of its own and is proved again, since no edge door there reads a component's certificate
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P1
cost: M
pr: 10717
---

Left by the build of
`a-chords-locus-certificate-is-not-its-section-components-cut-to-its-span`,
and disclosed at O5 (`crates/geom-brep/README.md`).

A chart search's certificate names its support and is held by its
component as a march's is, but no edge door reads it. The doors of an edge
on a spline wall (`edge_nurbs::residual_nurbs_limbs` and
`nurbs_pair_limbs`) prove one certificate that also holds what is asked of
the edge itself, its crossing angle at each sample over its own extent, so
there is no locus part to read apart.

Two readers of an edge there read its stored net over the net's whole
knot domain: that proof and the image on the wall
(`carrier_net::carrier_span`). The trimmed volume lane was a third and
refused a sub-range outright. It splits a stored image at its edge's ends
now (`work/quad/a-fitted-cap-cut-by-planes-has-a-sub-range-trim-image.md`,
closed).
So a chord on a spline wall, and that chord alone, still stores its
component's net cut to its span (`chord_join::cut_arc`). Stored whole while the volume lane still refused, as
every other chord is, a component cut into several was charged to each of
its chords, and four rows that build refused with
`QuadratureUnsupported` (three of
`a_cone_across_a_lofted_wall_is_joined_on_its_section_value`, one of
`a_lofted_cylinder_less_a_ball_holds_its_volume`). They have not been run
stored whole since that lane changed.

**A loop's chord there is not cut** (PR 10281, which gave a closed branch
on a wall its periodic carrier): it stores the whole loop and its span, and
the edge doors read the loop's view over that span. It is proved again all
the same, since those doors read no component's certificate.

**What to build**: split those doors' result as check 6 is split: the
locus part (limbs 1 to 3 and the wall's image) read from the component's
certificate, and the crossing angle asked of each edge. Then store
the whole curve and drop `cut_arc`.

## Built

The doors' result is split. `edge_nurbs::spline_limbs` proves limbs 1 to 3
through the wall's images, and the certificate holds those images
(`locus_certificate`, `Prover::Charts`). `edge_nurbs::spline_crossing` asks
each edge its crossing angle over its own extent, whether its proof is read
or made (`LocusCertificate::of_spline_edge`). A chord stores the whole
curve, and `cut_arc` is gone. Such a chord's image leaves the side beside
it an ulp off a knot, which the volume lane reads up to the knot
(`props/quad/trimmed.rs`, `composite_piece`).

A loop's chord reads its component's certificate too, past the base turn
as within it: the images span one turn, and each foot is read whole turns
back (`edge_nurbs::Run`). At an enclosure an interval past the turn is
still no piece of what was proved, so such a chord is proved again there.

The spline lanes' older rows still run doors that no edge runs:
`the-spline-lanes-rows-run-three-doors-no-edge-runs`.

What is left of a whole net's cost an edge:
`work/pcert/a-spline-walls-row-is-bounded-over-its-carriers-whole-net-for-each-edge.md`.
