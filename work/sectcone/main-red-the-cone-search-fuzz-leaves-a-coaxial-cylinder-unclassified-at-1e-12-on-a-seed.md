---
id: main-red-the-cone-search-fuzz-leaves-a-coaxial-cylinder-unclassified-at-1e-12-on-a-seed
kind: issue
title: Main red at a seed (1e-12): the cone search fuzz leaves a coaxial cylinder far out unclassified, Tangent(coc_coax…)
status: open
opened: 2026-12-15
---


Found by HELDRECORDS' hosted probe of topo's slow set at ε 1e-12 for
PR 9314 (merge base `5e22e8186`, run 49454650723), and replayed locally
on the PR's head (`d7f80b5d5`): red on both, so it is main's. The PR
does not touch `section_cert`.

## What

`crates/topo/src/boolean/section_cert/cone_search.rs`,
`the_cone_arms_agree_with_the_traced_section` (its assertion at line
698), with
`CAD_TOLERANCE_EPS=1e-12 CAD_FUZZ_SEED=0xbb3e482b7ea18f8b CAD_FUZZ_EFFORT=1`:

> 1 mismatches: coaxial cylinder: cone apex (435.75, 615.62, −439.86),
> axis (0.2437, 0.9607, −0.1330), α 0.33047; coaxial cylinder r 898.37:
> margin inf: not classified: `Tangent("coc_coax…")`

A cone and a coaxial cylinder of radius about 900, some 800 from the
origin, are left unclassified where the traced section reads them.

## Not yet known

Which merge turned it red, and whether the margin reads `inf` because
the fixture's scale outruns the 1e-12 band.
