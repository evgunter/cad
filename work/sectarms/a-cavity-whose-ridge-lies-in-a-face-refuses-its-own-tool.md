---
id: a-cavity-whose-ridge-lies-in-a-face-refuses-its-own-tool
kind: issue
title: A block with a cavity whose ridge lies in a face refuses CoincidentShell when it meets the tool of that cavity again
status: open
opened: 2026-12-29
priority: P0
cost: M
---

The cube 0 to 4 on each axis, less the prism of section (3, 1), (4, 2), (3, 3) in
`x`–`z` over `y` 1 to 3, builds: a cavity whose ridge lies in the face `x` = 4.
That body and the same prism again:

| operation | should be | is |
|---|---|---|
| body less prism | the body | `CoincidentShell`, `Opposite`, on the prism's shell |
| body ∩ prism, either order | nothing | the same |
| prism less body | the prism | the same |
| the union | the cube | `a-block-a-loft-was-cut-from-refuses-the-loft-back` |

A clear box cavity and a box pocket answer the same operations rightly.

Read, not traced: every witness of the prism's shell lies on the body, and each
of its faces pairs with a wall of the cavity. `check_mutual`
(`crates/topo/src/boolean/shell_witness.rs`) then wants the body's shell to be
covered back by the prism's. A clear cavity is a shell of its own. Here the
cavity and the outside are one shell, joined along the ridge's slit, so it is
not covered.

Measured on 05ca671335e with ε 1e-9; the first two rows of the table at 1e-6 and
1.37e-12 as well.

**Done when** the four operations answer, in both orders and at the three ε,
and an operand whose shell covers another's in part only still cannot pass.
