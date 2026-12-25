---
id: a-crossing-near-a-partners-apex-runs-out-of-ruling-cells-in-one-order
kind: issue
title: A cone's crossing near its partner's apex, or with the two rulings nearly parallel, runs out of the ruling sweep's fixed cells, near the apex in one operand order and not the other
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found by `scalar/a-cone-pairs-crossing-by-its-closed-form` (2026-12-25), walking pairs toward the two places where a crossing's two closed-form rulings meet.

The ruling sweep refuses `SectionError::Spent` on its cell cap, `CELLS` (`crates/geom-brep/src/pair_section/ruling.rs`, 32 769 cells), a fixed constant that no caller can raise. The refusal names nothing about the pose that a user could act on.

**The poses**, on main at `213e36fee71`: the unit cone (apex at the origin, half-angle 45°) and a partner tangent to it from inside at `(0, ½, ½)`, over a region of radius 5. `ω` is the angle between the two rulings there.

- **A rod of radius 0.2** at `ω` 3e-2, 1e-2, 1e-3 and 1e-4: spent in both orders at ε 1e-9 and 1e-12, and at 3e-2 alone at 1e-6. At `ω` 0.1, 0.07 and 0.05 it escalates `ruling_cut_straddle` at the two finer bands and builds at 1e-6, and at 0.15 and above it builds at all three.
- **A cone of half-angle 0.2 whose apex stands `d` from the crossing**, at `ω` 1.2 and 0.7, ε 1e-9 and 1e-12, the unit cone first: spent at every `d` tried from 3e-2 down to 2e-4. **The other order builds** at ε 1e-9, down to `d` 1e-3 at `ω` 1.2 and to 1e-2 at `ω` 0.7, and escalates `ruling_tangency` or `ruling_discriminant` below that. So one intersection answers or refuses by which body is named first.

The order matters because `ConeRuledPose::against_cone` (`pair_section/cones.rs`) rules the first cone unless only the second's apex lies on the other. Each order sweeps another cone's rulings, and near the partner's apex the swept angle that holds the crossing is narrow on one of them.

**What would close it.** For the order: a choice of the ruled cone that follows the pose and not the operands, for example the one whose apex stands farther from the other cone. For the cap: `work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md` gives it its own refusal and lets a caller raise it, which does not make these poses cheap.
