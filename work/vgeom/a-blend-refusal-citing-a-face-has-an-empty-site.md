---
id: a-blend-refusal-citing-a-face-has-an-empty-site
kind: issue
title: a blend's site reads only BlendError::edge, so a refusal citing a face (FaceClearanceUncertified) lights and says nothing
status: review
opened: 2026-12-01
priority: P2
cost: E
pr: 8868
branch: vgeom/blend-site
---


Found by `vgeom/site-mark`. A blend's site (`eval/wire.rs`,
`wire_blend`'s refusal arm) is built from `BlendError::edge` alone.
Several `BlendError` arms cite a face instead: a 20 mm fillet of a 20 mm
box refuses
`FaceClearanceUncertified { face, margin, gap, cross_chain }`
(`crates/sweep/src/blend/`), and its `NodeErrorKind::Blend` site is
empty. So the viewer's site lane lights nothing, and the failed row says
no entry, though the refusal names the face.

This is the same omission `BooleanError::site` closed for booleans.

Wanted:
- a `BlendError::site()` in `topo::SiteEntry` shape, exhaustive with no
  catch-all, citing every face and edge an arm names (sweep's ground);
- the evaluator reads it through `eval::site` as it reads a boolean's.

Reproduce: `crates/viewer/tests/failure_site.rs`'s free-move fixture at
radius `SIDE` over every edge.

## Taken (2026-12-09, `vgeom/blend-site`)

`BlendError::site` (`crates/sweep/src/blend/mod.rs`) cites every face,
edge and vertex an arm names, the one it is about first, exhaustive with
no catch-all down through `UnbuiltEnd` and `BlendSite`; `BlendError::edge`
is now its first edge. `wire_blend`'s refusal arm reads it through
`eval::site::read`, and the node's sentence says "refused at" the
site's first named entry.
Pinned on `m5_pr12_fillet_node.rs`'s `an_inadmissible_radius_fails_the_node_typed`
(`FaceClearanceUncertified` on the unit cube at r = 0.625).
