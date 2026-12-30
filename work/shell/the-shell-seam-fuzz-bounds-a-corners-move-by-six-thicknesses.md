---
id: the-shell-seam-fuzz-bounds-a-corners-move-by-six-thicknesses
kind: issue
title: The shell's seam fuzz bounds how far a corner moves by six thicknesses, and a seam nearly tangent to a hole moves farther
status: open
opened: 2026-12-30
priority: P2
cost: E
---

`shell_pipe_tee::a_shell_does_not_depend_on_where_the_seams_are`
(`crates/sweep/tests/shell_pipe_tee.rs`) holds each corner of the cavity to
stand within `6·t` of the one it is said to be. A seam that runs nearly tangent
to a hole of radius `r` meets the grown hole up to about `√(2·r·t)` farther
along, which passes `6·t` where `t < r/18`. The draw takes `r` up to 6.2 mm and
`t` down to 0.3 mm.

**Seen** at ε = 1e-6 with `CAD_FUZZ_SEED=0xf46bf968f053ef01`, on main and on
PR 12253's branch alike: `t = 0.302` mm, a hole of `r = 5.644` mm, and a corner
that stands 1.905 mm from its own, where the bound is 1.814 mm. By reading, the
corner is right and the bound is not.

**To build**: a bound that the draw's own radii give, in place of the constant.
