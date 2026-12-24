---
id: a-profile-working-direction-claims-a-unit-and-is-held-as-two-numbers
kind: issue
title: Profile-internal directions that claim a unit are held as bare Vec2s: validation's chord frame, a fillet leg's travel direction, the tangent arc's departure
status: open
opened: 2026-12-05
cost: M
priority: P4
---


Found by the sweep of `boxfinish/unit-vec2` (the unit that made a
recorded direction a `geom_core::UnitVec2`). A recorded direction is now
the witness at every door that holds or turns onto one; these
directions inside the crate still claim a unit in a comment and are
held as two numbers:

- `seg::Seg::unit` and `seg::ChordFrame::unit` (`crates/profile/src/seg.rs`,
  "the unit chord direction `chord / len` ... Finite and unit either
  way"): validation's working chord frame, read by its predicates as a
  vector. A line's recorded director is minted from the chord
  (`seg::mint_director`), so this frame is the predicates' own; what a
  line records is the line-directions unit's
  (`a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners`).
- `sugar::Leg::dir` (`crates/profile/src/sugar.rs`, "the path's unit
  travel direction at the corner").
- `path::tangent_arc`'s `u` (`crates/profile/src/path.rs`), whose one
  production caller (`tangent_arc_geom`) hands it a `UnitVec2`'s value.
- `seg::ray_crossings`' `dir` and `arc_fillet::ray_circle`'s `u`: a
  ray's direction read by a containment or fillet predicate.

Repair shape: each takes `UnitVec2` where its producer makes one; a
predicate reading the components reads `.get()`.

**From PR 8364's fix pass:** `seg::validated_kind` mints a line's
director as `UnitVec2::normalized(s.chord)` beside `Seg::unit`
(`chord / len`): one segment's chord divided twice, the same arithmetic
in range. Not merged there: `Seg::unit` is read as a plain vector by
about fifty predicate sites, and a full turn stores its heading there
(`seg::full_turn`, `heading_on`), so typing it is this row's.
Also of this class: `validate::point_in_loop`'s containment ray,
`(cos, sin)` of a fixed angle handed to `seg::ray_crossings` as a
`Vec2` (`UnitVec2::of_angle`'s shape).

**2026-12-24, tracker clean-up.** Banded P4, cost M: a type made tighter, with no wrong answer.
