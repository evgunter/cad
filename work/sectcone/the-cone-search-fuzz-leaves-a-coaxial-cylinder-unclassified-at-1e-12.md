---
id: the-cone-search-fuzz-leaves-a-coaxial-cylinder-unclassified-at-1e-12
kind: issue
title: The cone search fuzz leaves a coaxial cone and cylinder unclassified, Tangent(coc_coaxial) at margin inf, at 1e-12
status: open
opened: 2026-12-15
priority: P3
cost: M
---

Filed by `heldrecords/edge-copies` (2026-12-15), from its hosted
probe of topo at `CAD_TOLERANCE_EPS=1e-12` with the slow set (run
49459644804, head `6cd7707b61`). The branch does not touch
`boolean::section_cert` or `geom-brep`.

## What

`crates/topo/src/boolean/section_cert/cone_search.rs`
`the_cone_arms_agree_with_the_traced_section` (shape 1) reports one
mismatch, reproduced locally at 1e-12:

    CAD_TOLERANCE_EPS=1e-12 CAD_FUZZ_SEED=0x7072972f22cf3ce2 CAD_FUZZ_EFFORT=1 \
      cargo nextest run -p topo -E 'test(=boolean::section_cert::cone_search::the_cone_arms_agree_with_the_traced_section)'

    coaxial cylinder: cone apex (-904.38, -208.50, -524.85), axis
    (0.3497, 0.8344, -0.4259), α 0.34964400284276853; coaxial cylinder
    r 1347.8152023964328: margin inf: not classified: Tangent("coc_coaxial")

The neighbouring rows here are about coaxial cones
(`the-cone-search-fuzz-reads-near-coincident-coaxial-apexes-intractable`)
and a coaxial torus
(`the-cone-search-fuzz-classifies-two-components-where-the-trace-finds-none-on-a-coaxial-torus`);
this is a cone × cylinder pose, read `Tangent` with an infinite margin.

## Owed

Say whether the coaxial cone × cylinder reading at this pose should
classify (and as what), or whether the fuzz should skip the pose, and
pin the seed beside the fix.
