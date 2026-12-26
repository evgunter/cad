---
id: main-red-two-interval-rows-no-row-holds-at-5fccf6b6
kind: issue
title: Main red (slow set): a node's unexpressed values mint no hole wall, and loft_prism's lanes differ at a pcurve meter
status: open
opened: 2026-12-24
priority: P1
cost: E
---


Found by LATHE's document-slides lane (PR 10389), 2026-12-24, in `editor-core`'s slow set: local, opt-level 1, default ε. Both read the same without that PR's change, on `lathe/oblique-lines` at `9c83e345d` (main as of 2026-12-24), and again with it on `5fccf6b61b`. Not bisected.

- `a_symbolic_nodes_key_is_its_expression_and_its_number::a_nodes_values_with_no_expression_keep_their_names_whatever_was_minted_before` panics at its premise, `the hole's wall mints` (`:337`).
- `the_lanes_record_alike_at_the_nominal_interval::loft_prism` (`:119`) lists no difference between the lanes, and reads one: `("geom_brep::PcurveInterval::Meter:Positive:Choice", "geom_brep::SessionBoxRead::Reach:Positive:Choice")`.

Wanted: whether each new reading is right, then the pin or the code.
