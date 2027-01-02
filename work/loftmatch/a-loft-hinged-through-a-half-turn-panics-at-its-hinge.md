---
id: a-loft-hinged-through-a-half-turn-panics-at-its-hinge
kind: issue
title: A loft hinged on a section's edge and turned half a turn panics where its hinge is put at rest
status: open
opened: 2026-12-26
priority: P2
cost: M
---


A recipe panics in a debug build. Seen on 2026-12-26 at `cbda3454e99`,
while building a fixture for `GeomPred::Offset`.

**The recipe.** A `Node::Loft` of three sections, each the rectangle
`x ∈ [0, 2]`, `y ∈ [−½, ½]`, with `v_degree` 2 and
`LoftMatch::InOrder`. The second is stationed by
`StationMove::Spin { about: Y, by: −π/2 }` and the third by
`Spin { about: Y, by: −π }`, so the side `x = 0` lies on the axis and is a
hinge that all three share.

**What happens.** The `debug_assert` of `EdgeCurveSpec::at_rest_on_pair`
(`crates/geom-brep/src/certify.rs`) fires: "at_rest_on_pair re-states a
scaffold; state the description instead of re-asking the scaffolding door".
It is reached from `hinge_at_rest` (`crates/sweep/src/loft.rs`) through
`rest_by_wedge`, `store_demanded` and `Body::describe_at_rest`.

**Read from the code, not tested:** the two caps make half a turn about the
hinge, so they are one plane there and the wedge demands a conventional
description, which is the one arm of `store_demanded` that reaches
`describe_at_rest`. A release build has no such assertion, and what it
stores was not looked at. The same loft with its section clear of the axis
does not take this path.

## Owed

The loft builds, or refuses with a typed reason, with this recipe as the
test.
