---
id: a-block-with-a-face-in-a-torus-node-plane-refuses-a-cap-that-is-nowhere-near-it
kind: issue
title: A block with a face in the plane where a torus's two ovals meet refuses every Boolean with a cap of that torus, though the cap is nowhere near that plane
status: open
opened: 2026-12-30
priority: P2
cost: M
---


The cap at `z > c` (c = 1.2, 1.7, 2.2) of the torus of radii 2 and 1 about `y`,
and the block `z` from -1 to `c` under it. `z = -1` is R − r off the axis: the
torus's whole surface has a node there, and the cap, all of it at `z > c`, has
nothing. At 1e-9 and 1e-6, with PR 12196 at `492d36b8011`, main at `5a55901dc9d`
and `copies_closed_edge` letting a spline through
(`a-cap-of-a-torus-standing-on-a-block-refuses-its-union`):

- both differences and the common part refuse `FallbackExtentUnsupported`,
  "tangent or near-tangent carriers";
- the unions refuse `CurvedPairUnsupported` at `InteriorLoopGuard`.

With the block's bottom at -4, -1.7 or 0.4 all of them build.

Read from the code: `section_cert::torus_plane` hands a tangency a point only
where the height has an extreme there. At this node it has a saddle, so the pair
is `Section::Tangent`, which `certify_section_pair` refuses without asking
whether the node is in either face.

**Done when** these poses build, by a rule that shows that neither the node nor
the loops through it reach both faces, and a cap that does hold the node still
refuses or answers rightly.
