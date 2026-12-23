---
id: a-bulge-arc-beside-a-line-stops-in-validations-span-readers-over-a-box
kind: issue
title: A bulge arc beside a line stops in validation's span readers over a box, where its crossing with the line is found through the half-chord's root
status: open
opened: 2026-11-22
priority: P2
cost: H
---


Found by the signed-radius unit
(`a-verb-stores-a-radius-as-a-magnitude-and-the-symbolic-tier-cannot-use-the-sign-its-gate-decided`),
measuring each arc verb over a box against a merge-base tree.

**Measured** (`Sym<Interval>`, the shipped rules, one whole-box replay,
`m10_8_arc_family_interval::replay`): a 4 × 2 mm blank whose right side
is one `arc_to(Bulge)` leg from `(4, 0)` to `(4, 2)` mm, the bulge a
variable over `0.5 ± 0.02` (and `−0.3 ± 0.02`), extruded 1 mm.

- **Before the radius was stored signed:** the profile validates, and
  the extrude refuses `carrier_matches_mapped_source` `[0, 2.3e-4]`
  (`[0, 5.6e-4]` clockwise). The document certified no box.
- **With the radius stored signed and the rim registration retired:**
  the replay stops one stage earlier, in guided validation, between the
  line and the arc that share the vertex `(4, 0)`: `arc_span`
  `[-1.7e-4, 1.5e-4]` (2 of 3 undecided) and `line_span` (1 of 3). The
  document still certifies no box.

**Where it comes from.** `seg::line_arc` finds a secant line's two
crossings as the centre's height along the line plus and minus the
half-chord `√(r² − h²)` (`Line2::half_chord`), and reads each against
both segments' spans. One crossing is the shared vertex. Here
`r² − h²` is the squared apothem, a perfect square of a rational
function of the bulge, and the vertex is `height − apothem`: the root
has to come back as the apothem with its sign, which is the open
question `work/decide/the-apothems-sign-is-a-value-read.md` holds.
Before, the retired registration `rim(a) ≡ radius` gave the tier
`radius² = ‖a − c‖²` through `sqrt(X)² = X`, and the span readings
decided through it; registering the squared form in its place
(`‖a − c‖² ≡ radius²`, true at every parameter value) was tried and
does not restore them.

The same pair on a tangent arc decides (the line is tangent, one
candidate, no root); on a via arc and a fillet the replay stops in
validation on both trees (`carrier_line_circle`, then `arc_span`).

**What would close it.** A pair reading that takes a shared vertex from
the loop's structure, not from the carriers' crossing; or the
half-chord's root read through whatever DECIDE rules on the apothem's
sign.

**The tests that say it is closed.** The document above validates over
its box, and what the extrude then refuses is reported by payload.

## A fused verb's side arc beside its fillet stops the same way (2026-12-20, boxfinish/side-arcs-record-radials)

Measured on main `69edb32daf` at `Sym<Interval>`, shipped rules,
each parameter carrying its bracket (`Sym::param_over`), validated
guided by the `f64` record. The loop: `arc_fillet(Center { c, Cw,
p })`, fillet `r = 0.5`, `toward(1, 0)` to `(4, 0)`, then
`line_to (4, 3)`, `(−1, 3)`, `Start`, with `c = (0, 0)` and
`p = (0, 2)` at the centre of the box. Every refusal is the pair
segment 0 × segment 1, the `Center` side's arc and the fillet arc,
adjacent and tangent at their shared vertex:

| box | `1e-6` | `1e-5` | `1e-4` | `1e-3` | `1e-2` |
|---|---|---|---|---|---|
| `p.y` | ok | `arc_span` ±3.2e-9 | `carrier_circles_external` ±4.6e-8 | ±4.6e-6 | ±4.6e-4 |
| `r` (`± h/5`) | ok | ok | `arc_span` ±5.5e-9 | `carrier_circles_external` ±8.5e-8 | ±8.6e-6 |
| `c.x` | ok | ok | `carrier_circles_external` [−7.5e-9, 5.0e-9] | [−7.5e-7, 5.0e-7] | [−7.5e-5, 5.0e-5] |

The width goes as the box squared. The fillet's centre is on the
side's offset circle by the intersection's algebra, but the margin
`‖c₁ − c₂‖ − (r₁ + r₂)` reads it back through a root of a form that is
not a square. So a side arc of a fused verb validates over no box
wider than about `1e-5`, and recording its radials cannot move this
stop: neither `carrier_circles_external` nor `arc_span` reads a
radial. A line×line fillet beside a line along an exact axis does
validate over `±0.1` (`profile`
`a_filleted_rectangle_along_its_axes_validates_over_a_box`); the same
rectangle with its sides set by an `f64` quarter angle refuses
`line_span` ±8.1e-4 at `±0.01`, because its director is not an axis.
The pair reading this row names, a shared vertex taken from the loop's
structure rather than from the carriers, would close the arc×arc case
as well.
