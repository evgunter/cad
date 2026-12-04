---
id: the-filleted-brackets-registry-count-drifts-one-decision-either-side-of-its-pin
kind: issue
title: m10_9_what_the_registry_buys: r2_filleted_bracket's door discharges 51 decisions against a pin of 50 at the default eps and at 1e-6 (49 on the nightly of 2026-12-02); r2_link has since read its pin again
status: open
opened: 2026-12-02
priority: P1
cost: E
---


Filed by GREEN (lane `green-p1-batch-a`) from
`work/green/main-red-the-registry-buys-68-decisions-on-the-link-against-a-pin-of-60`.

## Measured

`crates/editor-core/tests/m10_9_pins_interval.rs`
`m10_9_what_the_registry_buys` (slow set), its closing assert:

- default ε, GREEN's probe run 47051226843 (main `d3109c20d6` plus the
  batch's edits, none of which reach this row): `r2_filleted_bracket: the
  door discharges Some(51) decisions, measured 50: SymCounts { symbolic:
  1336, …, numeric: 1596, …, frozen: 375 } vs SymCounts { symbolic: 1285,
  …, numeric: 1647, …, frozen: 375 }`.
- 1e-6: the same 51 against 50, to the decision, on GREEN's probe run
  47089951975 (main `e3e6351a96`). A day earlier the nightly read 49
  (run 46817639255, main `0bc2bfd6e2`: 1304/1568 vs 1255/1617).

The GREEN row's own reading, r2_link at 68 against 60 (main `e0ec409b2`,
2026-11-24), no longer shows at the default ε. The count drifts with
main, and no merge is named for any of the moves.

## Held by

`test_utils::pinned_red::row` at every ε row (`EVERY_ROW`), pinned to
`Some(51) decisions, measured 50`. 1e-12 reads the same 51 (probe run
47094980035).

## Done when

The merges that moved the filleted bracket's count are named. Then the pin
is re-cut with them, or the move is shown to be a registrant that stopped
discharging and is fixed. Then the pin comes out.
