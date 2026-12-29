---
id: a-loft-wholly-inside-a-block-refuses-to-fill-its-own-cavity
kind: issue
title: A clear cavity cut by a loft refuses ShellWitnessExhausted when the same loft fills it
status: open
opened: 2026-12-29
priority: P1
cost: M
---

The block `x` −3 to 1.4, `y` ±3, `z` −1 to 4, less the loft of squares of
half-widths 1, 1.2, 1 at `z` 0, 1, 2 (degree 1), builds with a clear cavity. Its
union with the same loft refuses `ShellWitnessExhausted` in either order at ε
1e-9, 1e-6 and 1.37e-12: 18 witnesses on the boundary, 16 in band. It should be
the block.

A clear cavity of planar walls, a box's or a prism's, fills again, so this is
about the spline walls. Not traced: which witnesses read in band, and why the
shell is not asked the `On` question, which answers for the planar ones.

**Done when** the union is the block, in both orders at the three ε.
