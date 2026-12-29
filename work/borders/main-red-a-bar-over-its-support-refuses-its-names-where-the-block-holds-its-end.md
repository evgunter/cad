---
id: main-red-a-bar-over-its-support-refuses-its-names-where-the-block-holds-its-end
kind: issue
title: Main red (slow set): a bar over its support, cut by a block that holds its end, refuses its names where the tool's parts meet
status: dispatched
opened: 2026-12-26
priority: P1
branch: borders/a-fused-tools-steps-are-named
---

`a_bar_over_its_supports_edges_is_a_piece_of_a_piece`
(`crates/editor-core/tests/intent_dprime3_assemble_product_slot.rs`, slow
set) fails on main at 9268d56f647 at the default ε: the case `one`, a bar over
one support and the block that holds the bar's end alone, which the row says
is named, refuses. "No naming rule covers this construction ... seam vertex
17v3 stands where parts of the cutting tool meet."

It is not among the reds of the nightly of 2026-12-26, which ran at
8ac85a28f17. PRs 11313 and 11379 are among what landed on
`crates/editor-core/src/names` and `src/eval` between the two; neither was
bisected. Found by DOCTAIL (PR 11540), which touches no naming.
