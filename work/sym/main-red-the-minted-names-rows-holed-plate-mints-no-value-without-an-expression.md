---
id: main-red-the-minted-names-rows-holed-plate-mints-no-value-without-an-expression
kind: issue
title: main red: the row on names of values with no expression fails at its premise, since its holed plate mints none
status: open
opened: 2026-12-24
priority: P2
cost: E
---


`editor-core`'s
`a_symbolic_nodes_key_is_its_expression_and_its_number::a_nodes_values_with_no_expression_keep_their_names_whatever_was_minted_before`
(`crates/editor-core/tests/a_symbolic_nodes_key_is_its_expression_and_its_number.rs:337`)
fails on main at `d29b9aae7` (2026-12-24, a debug build in a cloud
container, default ε). It is in the slow set, and was met in PR 10499's,
which fails with the same text.

It fails at its premise, "the hole's wall mints": the replay of an extruded
plate with a round hole mints no value without an expression. The property
the row is for, that a node's names do not depend on what was minted before
it, is then not tested.

The cause is unknown and the row is not bisected. If the wall now keeps its
expressions, the row needs another document that mints.

## 2026-12-25 (GREEN, lane B, PR 11220)

The same red as BOXFINISH's `main-red-the-holed-slabs-wall-mints-no-value-without-an-expression`,
which holds the pin: it turns at PR 10346's merge `d87b4626929` (bisected).
