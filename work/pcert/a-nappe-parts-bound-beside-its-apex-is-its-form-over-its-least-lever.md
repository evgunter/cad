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
(`3.3e-6` and `6.2e-7` m), which can be the other nappe's distance and is
no bound on this one's.

The verdict is right, and the number is a bound. It is only no help to
whoever reads the refusal. In 3,602 random readings no carrier went from
certified to refused by it.

**A repair to weigh:** the apex is a point of the nappe, so a part is
within `√(ρ_hi² + |z|_max²)` of it, as `sheet_apex_reach` reads a sheet.
The lesser of that and the lever's reading bounds the part by its own
distance from the apex, and never by the other nappe.
