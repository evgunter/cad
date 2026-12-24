---
id: moves-of-drops-the-third-angle-near-gimbal-lock
kind: issue
title: chain_turns drops the third angle within 1.5e-8 of the chain's pole, so a written turn differs from the one it was read off
status: open
opened: 2026-10-25
priority: P2
cost: E
---

`editor_core::mate::chain_turns` (`crates/editor-core/src/mate/value.rs`) reads a rotation as the turns about `x`, `y` and `z` that a placement's values write. Where cos β is in (0, √ε_f64], about 1.5e-8, it takes the pole branch and answers γ = 0, dropping the true γ. The branch is exact only at the pole itself.

Found by PR 5693's review (sure, measured) in the viewer's `moves_of`, which has since gone; `chain_turns` is its successor and has the same fallback. The gaps measured then, between the written motion and the one it was read off: 2.0e-9 at β = π/2 − 1e-9 (γ = 3), 2.0e-8 at π/2 − 1e-8, and 2.4e-8 at −π/2 + 1.4e-8. At an ε of 1e-9 m, a point 5 cm from the origin is drawn off by more than ε. A copy that a mate solves to within that distance of the pole is plausible. The numbers have not been measured again on `chain_turns`.

**Fix (the reviewer's):** in the fallback keep γ = atan2(r10, r00) and solve α from Ry(β)ᵀRz(γ)ᵀR, so that the branch is exact over its whole width.

**Rows.** `the_chain_read_turns_as_the_rotation_does_at_and_near_its_pole` (`crates/viewer/tests/bundle_editor.rs`) reads the pole and 1e-6 off it, on either side of the gap. Add β = π/2 − 1e-9 and −π/2 + 1.4e-8.
