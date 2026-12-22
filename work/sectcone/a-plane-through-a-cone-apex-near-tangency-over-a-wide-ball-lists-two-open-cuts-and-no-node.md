---
id: a-plane-through-a-cone-apex-near-tangency-over-a-wide-ball-lists-two-open-cuts-and-no-node
kind: issue
title: A plane exactly through a cone's apex near tangency, read over a ball of radius 1e4, lists two open cut components and no node
status: open
opened: 2026-12-20
priority: P3
cost: M
---


Filed by PR 9603's fix pass (U3, `sectcone/plane-cone-on-the-value`), from finding 6 (a NOTE, unsure) of its single FULL review (head `8c4393a13f`).

## What the review saw

A review probe (branch `sectcone/review-9603-r1`, commit `0e88776cce`, run 50683750575, log `above.log` lines 847–919) reads the pair of `geom-brep` `a_plane_against_a_cone_is_built_on_the_section_value`'s cone (half-angle 0.5) against a plane exactly through its apex, turned `θ` short of tangency so that `D = sin θ` levered at the region's reach is `m` band escalations (`m` = 4, 40, 400, 4e4), over balls about `(0, 0, 0.3)` of radius 3, 100 and 1e4, both placements, both member orders. Over the radius-1e4 ball, at every `m`, the value lists two open components with cut ends and no node, though the ball holds the apex (0.3 from its centre); over radius 3 and 100 the node is listed and its `above` agrees with the oracle.

## Likely mechanism, not traced

`pair_bound`'s rounding charge (`crates/geom-brep/src/intersect.rs:3174`) is levered at the region, so over a ball of radius 1e4 the apex stand-off a rounding gap leaves reads as a far branch start past the band, and the pose reads as an open conic (two branches) rather than the line pair. The two components' carriers were not identified (an open conic's branches would carry `Unminted(Hyperbola)`). It is the same region-against-face class as `the-plane-cone-value-reads-a-virtual-apex-pair-over-the-region-not-the-face`.

## Done when

The pose's components are identified, and either the value lists the apex's node there, or the listing is shown sound and a row pins it with its reason.
