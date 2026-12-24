---
id: the-rim-bend-reading-levers-its-sagitta-at-the-rims-length
kind: issue
title: The rim arm's bend-sign reading levers its sagitta at the rim's length along it, not at the faces' shared run
status: open
opened: 2026-12-15
---

Found by designer A on the PR 9314 fork (`[ev]` PR 9384), outside
that PR's scope.

`contact_verify::bend_changes_sign`
(`crates/topo/src/boolean/contact_verify.rs`) is asked by the glue
door's rim arm whether an in-band second order is a bend that changes
sign along a shared rim. It reads `table_extent` with no reach. Its
second-order arm is therefore the rim's own extent along the rim
(`geom_brep::edge_extent_sup` over `[t0, t1]`). That is a length along
the locus, where the two carriers do not part, not the run both faces
hold off it.

PR 9314 levers the table's second order at the faces' shared run off the
locus (`geom_brep::shared_run`; `crates/topo/README.md`, tier 3′, as
`[ev]` PR 9384 states it). The rim's bend reading has no faces' covers
threaded in, so it keeps the old arm.

A longer arm reads a sagitta definite sooner. Here a definite sign at two
stations reads as the sheets crossing (`signs_both_ways`). So the rim's
length can decide a sign change that the shared run would hold in band.

Not measured: no witness has been built where the two disagree.

The surface-level `tangent_locus_relation`, which knows no faces, has the
same arm. Only tests call it now
(`work/honeone/contact-verify-levers-a-tangency-at-the-locus-not-the-faces.md`,
closed).
