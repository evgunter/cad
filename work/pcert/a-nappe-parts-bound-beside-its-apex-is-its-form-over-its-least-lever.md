---
id: a-nappe-parts-bound-beside-its-apex-is-its-form-over-its-least-lever
kind: issue
title: Limb 2 reads a nappe's part beside the apex at its form over its least lever, so a refused cone edge can be told as tens of metres off
status: open
opened: 2026-12-23
priority: P4
cost: E
---



Found by SCALAR's PR 10086, measuring what it moved.

`crates/geom-brep/src/pcurve_cache/projected.rs`'s `Meters::certified`
reads a cone part on its nappe at `|f|`'s sup over its lever's floor. The
sup is taken at one end of the part and the floor at the other, so beside
the apex, where the lever runs to zero, the bound is as loose as the lever
varies over the part. A ruling `1.0e-7` off a cone of half-angle `1.5e-3`,
over `[0, 0.0675]`, is refused at `|C| ≤ 43.8` m (ε `4.5e-9`), and one
`5.9e-9` off at 29.3 m. Before that PR the number told there was `√|f|`
(`3.3e-6` and `6.2e-7` m).

`√|f|` bounds the distance to this nappe on every part whose signed height
stays on it. In the meridian half-plane `|f| = |a·b|`, with
`a = ρ cos α − σz sin α` and `b = ρ cos α + σz sin α`. Where `σz ≥ 0`,
`b − a` and `b + a` are both non-negative, so `b ≥ |a|`, and the foot on
`a`'s line is on this nappe, at `|a| ≤ √|a·b|`. Only on a part that reaches
`σz < 0` can `√|f|` be the other nappe's distance and no bound on this
one's. Both rulings above start at the apex and stay on their nappe, so
the smaller number was a bound there.

The verdict is right, and the number is a bound. It is only no help to
whoever reads the refusal. In 3,602 random readings no carrier went from
certified to refused by it.

**Repairs to weigh:**

- Where a part's `σz` floor is not negative, take the lesser of the
  lever's reading and `√|f|`. That gives the old number back on the
  rulings above.
- The apex is a point of the nappe, so a part on either side of it is
  within `√(ρ_hi² + |z|_max²)` of it, as `sheet_apex_reach` reads a
  sheet. The lesser of that and the lever's reading never takes the other
  nappe's distance.
