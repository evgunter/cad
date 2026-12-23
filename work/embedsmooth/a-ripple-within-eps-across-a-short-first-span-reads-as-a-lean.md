---
id: a-ripple-within-eps-across-a-short-first-span-reads-as-a-lean
kind: issue
title: A copy of a row off by less than ε leans its wall by the offset over the first span, which the angle's longer reach reads as a crease
status: open
opened: 2026-12-23
priority: P2
cost: M
---

An edge's angle is judged at a reach (`edge_wedge`'s arm) that can be much longer than the wall's first knot span across the edge. Let one wall's copy of a shared row stand off by `δ`, and let its next row of control points stand where it should. Then the wall truly leans by `δ/h` over the first span `h`, though it departs from where it should be by only `δ`. At `δ = ε/2`, `h` = 1 mm and a reach of 0.1 m, that reads as 50 ε: a crease, or no class at all.

**Who meets it.** A file whose control points were rounded coarsely, where two walls should touch. Copies that agree to 1e-15 m read about 1e-4 ε, so a body that this kernel builds does not.

**What to decide.** Whether an angle may be judged at a reach past the stretch over which the wall holds that direction. The reach's rule is C7's (`crates/geom-brep/README.md`).

Found by a designer weighing C7's rule on two copies of one row (PR 9843's question). Computed by hand, not run in the kernel.
