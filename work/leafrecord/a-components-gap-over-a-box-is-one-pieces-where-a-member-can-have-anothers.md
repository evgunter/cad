---
id: a-components-gap-over-a-box-is-one-pieces-where-a-member-can-have-anothers
kind: issue
title: Which component continues an old edge is decided on one piece's gap, where a member can have another's
status: open
opened: 2026-12-25
priority: P3
cost: E
---

`passes_nearest` (`crates/topo/src/offset_derive.rs`) folds a spline's feet over
its knot spans by `geom::Foot::least` and hands out the kept one's `seed` and
`gap`, with nothing of the feet that the box did not tell from it.

`continuing_at` then decides which component of a marched section continues the
old edge on the difference of two such gaps (`OffsetDeriveRead::SectionBranch`).
Over a box where one component's pieces tie, a member's gap to it can be smaller
than the kept piece's, so the box can decide for a component that a member
decides against. The decision is read at the band and the pieces' gaps differ by
less than the box shows, so it needs a tie wider than the band's escalation, and
two components about as near. By reading, no such body is known.

Its other two readers are safe. `feet_of_span` hands on places to seek the ends'
feet from, and a corner put at the place lies on both surfaces wherever along
the section it stopped.

**Cure**: decide on the bounds of a member's own gap, which the foot now carries
(`Foot::own`, private to `geom`): the least of the feet that the box does not
tell apart.
