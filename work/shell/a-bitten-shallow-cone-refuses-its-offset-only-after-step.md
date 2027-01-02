---
id: a-bitten-shallow-cone-refuses-its-offset-only-after-step
kind: issue
title: A shallow cone with a quarter bitten out past its axis shells as built and refuses the same shell once read back from STEP
status: open
opened: 2026-12-29
priority: P3
cost: M
---

Found by a review of PR 12078 (2026-12-28). Run, not only read.

A cone of radius 1 and height 0.25 with a quarter bitten out past its axis
shells at 0.03 as the Boolean left it. Written to STEP and read back, the same
body refuses the shell, the axial door and the general door at 0.03. The
offset doors pick the moved hyperbola's branch by the old edge's middle in
its carrier's own parameter, and the two bodies' carriers run at different
speeds along the same curve, so their middles are different points
(`offset_axial.rs`, `mint_carrier`; `offset_derive::section_components`).

One move of 390 random ones refused only after STEP too, and one built only
after it. A reading that does not hang on the carrier's parameter, the
face's nappe for one, answers both alike.

P3: interop.
