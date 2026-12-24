---
id: main-red-the-holed-slabs-wall-mints-no-value-without-an-expression
kind: issue
title: Main red: the row that holds the names of values with no expression meets a body that mints none
status: open
opened: 2026-12-24
priority: P3
---

`editor-core::all a_symbolic_nodes_key_is_its_expression_and_its_number::a_nodes_values_with_no_expression_keep_their_names_whatever_was_minted_before` (slow set) is red on main at the default ε: its premise "the hole's wall mints" fails, since the replay of the plate with a round hole mints no value without an expression.

PR 10346's merge `d87b4626929` turned it: the row passes at `40ab61d2453` and fails at the merge, on one machine, and between the two main took in only a new crate that `editor-core` does not use (`text-outlines`). Nothing further was traced. That PR asks a line's height over a plane at the line's two ends before it takes the bracket that `identity_bracket` (`crates/geom-brep/src/edge_nurbs.rs`) mints, so the likely reading is that no edge of this body reaches the bracket now.

If so, no answer is wrong and the row is left with nothing to hold: it needs a body that still mints such a value, so that its two mutants (a name counted over the whole replay, and a node with no scope of its own) are red again.
