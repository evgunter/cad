---
id: whether-two-faces-share-an-area-is-held-against-epsilon-as-a-mean-width
kind: issue
title: Whether two coplanar faces share an area is decided on the mean width of what they share, which is no distance
status: open
opened: 2026-12-23
priority: P2
cost: M
parent: a-mean-width-or-thickness-is-not-a-distance-margin
---


A site of the parent, taken out of it by the designers of `[ev]` PR 10034 on 2026-12-23, because it asks nothing about a turn. `shared_width` (`crates/topo/src/chart_region.rs`, predicate `chart_region_area`) certifies that two faces on one plane, or one chart, touch along an area and not along a line. It takes the area of what they share over that region's perimeter, a mean width, and asks for a definitely positive one. DESIGN `[intrinsic.epsilon]`: a mean width decides nothing against ε.

**What the question is.** A contact along an area against a contact along a line. What proves an area at a distance is a stretch inside both faces that is longer than the band: a piece of a ray in the surface that lies in both. That is a length at which points are or are not in both faces.

**A pose to keep.** "A point definitely inside both faces" was tried on paper and is too strict by a factor of two: it would refuse a shared strip 15ε wide, which passes today and should.

`chart_region`'s `interior_witness` already searches for a point in both, and declines off a plane. Which charts need an answer, and what the readers in `census.rs` do on a refusal, is not worked out.
