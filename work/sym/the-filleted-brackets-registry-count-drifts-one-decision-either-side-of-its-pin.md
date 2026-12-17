---
id: the-filleted-brackets-registry-count-drifts-one-decision-either-side-of-its-pin
kind: issue
title: m10_9_what_the_registry_buys: r2_filleted_bracket's door discharges 51 decisions against a pin of 50 at the default eps and at 1e-6 (49 on the nightly of 2026-12-02); r2_link has since read its pin again
status: closed
opened: 2026-12-02
priority: P1
cost: E
branch: sym/bracket-pin
closed: 2026-12-10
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

## 2026-12-10: bisected; three merges, none a registrant that stopped discharging (SYM, lane `sym/bracket-pin`)

Hosted probes (`probe.yml`, editor-core, the row alone, slow set). Each
probe commit set the bracket's `Door::Buys` to 9999, so the row failed
and printed its raw count whether or not it was pinned. The table gives
the bracket's discharged count, then shipped `symbolic`/`numeric`/`frozen`
against door-shut `symbolic`/`numeric`. Default ε unless it says otherwise.

| build | count | shipped | door shut | run |
|---|---|---|---|---|
| `4dd7fb8f45` (PR 7686, where 50 was cut) | 50 | 1304/1565/373 | 1254/1615 | 48495915427 |
| `47d3123626`, `4fb72bac8b` | 50 | 1304/1565/373 | 1254/1615 | 48507778641, 48507798339 |
| `dc6604a106` (PR 7880) | **49** | 1304/1565/373 | 1255/1614 | 48507816152 |
| `79aaa81809` | 49 | 1304/1568/373 | 1255/1617 | 48507841966 |
| `0d7d0166be` (PR 7923) | **51** | 1336/1596/375 | 1285/1647 | 48507856873 |
| `6eb9ab4a05` (PR 7262's first parent) | 51 | 1336/1596/375 | 1285/1647 | 48496544856 |
| `5a102224a9` (PR 7262) | **58** | 1350/1610/375 | 1292/1668 | 48496539705 |
| main `f1ad5e4675` at default, 1e-6 and 1e-12 | 58 | 1349/1609/375 | 1291/1667 | 48495754870, 48497278879, 48497284073 |

- **50→49, PR 7880** (`tang/tangent-witness-limb2`: the tangent
  certificate reads limb 2 for its witness). The shipped replay does not
  move. Door shut, the tier now proves one decision that the door used to
  discharge (door-shut symbolic +1, numeric −1). The door has less to do;
  no registrant fell silent.
- **49→51, PR 7923** (`splice/pose-lies-reads-limb2`: one within-band
  reader for the pose's Lies, the edge certificate and the tangent
  witness). Each replay decides 60 more decisions and freezes 2 more
  forms. The door discharges 2 of the new decisions (shipped symbolic +32,
  door shut +30).
- **51→58, PR 7262** (`oneround/turn-lever`, `geom_brep::decide_at_reach`).
  The bracket's 14 `dihedral_wedge` Zeros are asked again at the bound
  from above, and the door discharges 7 of them, as GREEN's closed
  registry row traced.

In all three moves the shipped `symbolic` column holds or rises, so none
is a registrant that stopped discharging. That failure mode lowers the
shipped column. The nightly's 49 at 1e-6 on `0bc2bfd6e2` falls between
PR 7880 and PR 7923. Main reads 58 at every ε row, so the pin is re-cut
at `Door::Buys(58)` and the `pinned_red` wrapper comes out.

Signed: (SYM bracket-pin lane)
