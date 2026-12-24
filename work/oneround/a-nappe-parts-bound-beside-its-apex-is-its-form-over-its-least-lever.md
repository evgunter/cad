---
id: a-nappe-parts-bound-beside-its-apex-is-its-form-over-its-least-lever
kind: issue
title: Limb 2 reads a nappe's part beside the apex at its form over its least lever, so a cone edge that ends on the apex is refused, or told as tens of metres off
status: closed
opened: 2026-12-23
priority: P1
cost: E
closed: 2026-12-24
branch: oneround/nappe-beside-its-apex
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

**The number is a bound, and the verdict can be wrong.** A ruling that
ends on the apex and lies on its cone to about `1e-16` m is refused at
`23.3` m. It is the slant of a dimple 5 m across, revolved by a quarter
turn (sweep's
`probe_the_dimple_lune_through_revolve_across_the_slit_window`), once its
direction is one unit in the last place shorter than today's rotation
rounds it. Its last part is `1.8e-15` m long beside the apex, where halving
stalls. With today's direction it certifies at `7.4e-10` m. So whether main
builds such a body turns on a last bit. With the motion step's rotations, 2
of 1,084 lunes are refused (the 5 m size at 90° and 180°), and with today's
none. 3,602 random readings had shown no carrier go from certified to
refused, since none ended on its apex by a rounding.

**The repairs weighed:**

- Where a part's `σz` floor is not negative, take the lesser of the
  lever's reading and `√|f|`. That gives the old number back on the
  rulings above.
- The apex is a point of the nappe, so a part on either side of it is
  within `√(ρ_hi² + |z|_max²)` of it, as `sheet_apex_reach` reads a
  sheet. The lesser of that and the lever's reading never takes the other
  nappe's distance.

**Closed.** `Meters::certified` reads a part of a nappe at the least of
three bounds, each true of the part (`Meters::nappe_reading`):

- the lever's, where the foot on the nappe's line is certainly not behind
  the apex. Beside the other nappe of a narrow cone the lever is positive
  and the foot is behind, and the reading there was under the distance;
- `√|f|` and twice the part's depth behind the apex's plane. This is the
  first repair, made true of every part: the mirror image of a point behind
  the plane has its `|f|` and is `2|σz|` away;
- the reach from the apex, the second repair.

The two rulings above are told as `3.2e-6` m and `7.7e-7` m, and the ruling
into the apex certifies at either last bit. `√|f|` alone, the reading where
no lever was positive, was the double cone's distance
(`work/oneround/a-face-limb-two-reading-clears-a-carrier-on-the-other-nappe.md`).
Rows: `pcurve_cache/limb_bound_rows.rs`.
