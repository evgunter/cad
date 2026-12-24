---
id: a-spline-crossing-no-path-could-place-reaches-tier-3s-unreachable
kind: issue
title: A spline crossing that blocks every path reaches door_side's unreachable!, so tier 3 would panic
status: open
opened: 2026-12-24
priority: P2
cost: S
---

Found on 2026-12-24 beside `sect/clear-loops-skipped`, by reading, and
**not reproduced**: no body is known that reaches it.

`one_region::door_side` (`crates/topo/src/one_region.rs`) maps the face
door's refusals. It exempts `RegionRayExhausted`, `EdgeCarrierUnsupported`
and `CorruptFace`, and answers any other with
`unreachable!("the curved doors answer no {other:?}")`. One other does come
through: `region::meetings` blocks a path as `RegionRefusal::CrossingUnread`
where the kernel holds a spline crossing with no reach it can bound, or
where the ring composite meets a limit. `ray_walk::walk` returns that where
every path is blocked, `contain::region_placement` carries it, and
`RegionRefusal::of_face` makes it `PointInSolidError::SplineCrossingUnread`.
Tier 3's one-region clause and check 6 both call `door_side`, and check 6
reads a chart singularity there.

A spline edge cleared of a path by its cover is not crossed, and a point
joined to a placed one crosses nothing, so fewer paths are blocked than
were. Neither rules it out.

`a-kept-crossings-reach-leaves-crossing-unread-blocked` (SCALAR) is about
the same refusal's class, and not about this reader of it.

## Done when

`door_side` answers `SplineCrossingUnread` without a panic, by a decision on
which it is: exempt, as a face whose every path was set aside is, or
undecided, as a cycle read in band is. A row reads it, from a region built
by hand if no body reaches it.
