---
id: the-drum-unions-ask-refuses-past-its-split-ceiling-at-1e-6
kind: issue
title: The microradian drum union's embedding ask refuses at 265 splits at ε 1e-6, past its row's 256 ceiling, since PR 8722's split_axis rule
status: closed
opened: 2026-12-09
priority: P2
cost: E
pr: 8853
branch: embedwalk/census-reads
closed: 2026-12-09
---


Filed by GREEN (`green/drum-pair`), which met it red while greening the
file's two other rows and pinned it.

## What

`sweep`'s `a_near_right_angle_drum_pair::the_unions_ask_refuses_where_the_stuck_wall_meets_the_row`
(PR 8703) is red at ε 1e-6 on main: "A ∪ B: refuses where the stuck wall
meets the row, not at the depth floor: 265 splits". The row asserts
`report.receipt.splits <= 256`. The verdict is still the expected
`Refused(Uncertified { Departure, Edge })`, and 265 is still far short of
the depth-floor walk the row was written against (1,017 splits at the
default ε, PR 8703's measurement). Review probes read the ask at
230 (`A ∪ B`) and 221 (`B ∪ A`) splits at the default ε (48283393550),
under the ceiling, and 265 and 278 at 1e-6 (48283330323). The
row is in the slow set, so the gate's 1e-6 leg never ran it
(`scripts/ci-filter.py`'s slow-set notice); it reaches only the nightly.

## Bisected (hosted probes, `probe.yml` at ε 1e-6, `test(a_near_right_angle_drum_pair::the_unions_ask)`)

- `c30916a1dd` (PR 8703's merge) green: run 48273341288.
- `4dd8c2b66f` (PR 8726) green: 48275364370; `c4d5868783` (PR 8721)
  green: 48275394711.
- `4fc4b91ab1`, PR 8722's merge (`embedwalk/thin-torus`, "halve a
  touching cell first where one axis alone turns"), red at 265 splits:
  48273380466. Between it and `c4d5868783` only PR 8733 (work files)
  merged.

PR 8722's `clearance.rs` `split_axis` rule halves first the axis along
which a cell's chart line turns `TURN_FLOOR` or more, so the walk presumably
reaches the stuck vertex's cells by another route at 1e-6.

## Reproduce

After the pinning PR merges these pass on the pin: drop the pin
to see the count.

    gh workflow run probe.yml --ref main -f package=sweep \
      -f filter='test(a_near_right_angle_drum_pair::the_unions_ask)' -f eps=1e-6 -f slow=true

## Pinned

The row is pinned red at 1e-6 on "265 splits" (`test_utils::pinned_red::row`),
beside its 1e-12 pin (SPLICE's
`the-microradian-drum-unions-sector-bound-reads-no-departure-at-1e-12`).

The pin holds `A ∪ B`'s count alone; `B ∪ A`'s 278 is not held.

## Done when

The row's ceiling says what it is for at every ε: either the walk is
brought back under 256 at 1e-6, or the ceiling is re-derived (it has to
tell an early refusal from the depth-floor walk, whose count at 1e-6 is
not measured). The default ε is 26 splits short of the ceiling (230),
so a re-derived ceiling says what margin it keeps there too. Then the
1e-6 pin is lifted.

## 2026-12-10: measured, and the ceiling re-derived (PR 8853)

On main `47fbdfc848`, `A ∪ B` / `B ∪ A`, every ask `Refused(Uncertified { Departure, Edge })`:
early 230 / 221 at the default ε (48493833461) and 265 / 278 at 1e-6
(48493837295); with `unsigned_by_row` acting nowhere, the depth-floor walk,
936 / 935 (48493841156) and 1,630 / 1,367 (48493844847). The ceiling is
512, about 1.8× past 278 and short of 935; the 1e-6 pin is lifted.

## Closed (2026-12-09, PR 8853)

The ceiling is re-derived as `EARLY = 512` from the measured table
above, and the 1e-6 pin is lifted; the 1e-12 pin (SPLICE's) stays.
`EARLY`'s doc states that the depth-floor side is a measurement nothing
re-takes.
