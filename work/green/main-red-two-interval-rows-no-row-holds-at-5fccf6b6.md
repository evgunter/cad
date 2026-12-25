---
id: main-red-two-interval-rows-no-row-holds-at-5fccf6b6
kind: issue
title: Main red (slow set): a node's unexpressed values mint no hole wall, and loft_prism's lanes differ at a pcurve meter
status: closed
opened: 2026-12-24
priority: P1
cost: E
closed: 2026-12-25
---


Found by LATHE's document-slides lane (PR 10389), 2026-12-24, in `editor-core`'s slow set: local, opt-level 1, default ε. Both read the same without that PR's change, on `lathe/oblique-lines` at `9c83e345d` (main as of 2026-12-24), and again with it on `5fccf6b61b`. Not bisected.

- `a_symbolic_nodes_key_is_its_expression_and_its_number::a_nodes_values_with_no_expression_keep_their_names_whatever_was_minted_before` panics at its premise, `the hole's wall mints` (`:337`).
- `the_lanes_record_alike_at_the_nominal_interval::loft_prism` (`:119`) lists no difference between the lanes, and reads one: `("geom_brep::PcurveInterval::Meter:Positive:Choice", "geom_brep::SessionBoxRead::Reach:Positive:Choice")`.

Wanted: whether each new reading is right, then the pin or the code.

## 2026-12-25 (GREEN, lane B, PR 11220)

Both bisected over main's first-parent merges between the 12-24 nightly (`b5f71c32d3`) and the
12-25 one (`977a256b55`), editor-core's `all` at opt-level 1 with CI's opt-level-0 test-crate
wrapper, default ε.

- `a_nodes_values_with_no_expression_keep_their_names_whatever_was_minted_before` turns at
  BOXFINISH's PR 10346 (a line lies on a plane where its ends do): passes at `bc260e512a`, fails at
  `d87b4626929`. The hole's wall now certifies from its ends and mints no value without an
  expression, so the row fails at its premise. The PR names no such move for this row, so it is
  pinned red at every ε at main's reading on BOXFINISH's
  `main-red-the-holed-slabs-wall-mints-no-value-without-an-expression`, raised to P2.
- `the_lanes_record_alike_at_the_nominal_interval::loft_prism` is green on main (hosted probe
  51760248180, and the 12-25 nightly at every ε). It turned green at BOXFINISH's PR 10661 (the edge
  rule on main): red at `63552a2142`, green at `0a499276a4`.

This row closes.
