---
id: no-row-retakes-the-three-scalar-standing-of-the-traced-fillets
kind: issue
title: The fillet node's standing at f64, Interval and Sym<Interval> on the ten traced fillet files was measured once, by the M30 instrument, and no row re-takes it
status: closed
opened: 2026-12-13
closed: 2026-12-24
priority: P3
cost: E
---



Filed by the spine-token unit (PR 8474) at its review (item 9).

The unit owed a row that the fillet node stands alike at the three
scalars on the ten `editor-core` test files M30 section 6 traced
(`blend5_r1_probes`, `blend5_r2_probes`, `blend5_rim_support`,
`edit_ladder_rim`, `edit_bore_two_rims`, `band_closed_mixed_chain_names`,
`lib_sel1_geoselect`, `lib_u7_select`, `m6_composed_node`,
`review_m6_5_pr2_probes`). It was delivered as a measurement: M30's
replay instrument (`boxfinish/probe-5`, `m30_probe.rs`, never merged) run
over `editor-core`'s CI set on the unit's head.

- 16 of the 18 fillet builds stand `Ok` at all three scalars.
- 2 (`band_closed_mixed_chain_names`) fail at `Interval` and `Sym<Interval>`
  alike on a logged `shared_row_touch`.

Nothing in the suites re-takes this. Each document's `Sym<Interval>`
replay costs about 100–200 s, so ten suite rows would add a slow-set
cost the unit's two rows already pay once on one such fillet
(`a_fillets_spine_token_reads_alike_at_every_scalar`).

**What a fix has to supply**: either a slow-set row over the ten
documents at the three scalars (asserting the standing above), or a
nightly re-run of the instrument's count with its figures pinned.

## Closed (2026-12-24, tracker clean-up): not wanted

The measurement was taken and recorded. Taking it again on every run would cost ten `Sym<Interval>` replays of 100 to 200 s each, and `a_fillets_spine_token_reads_alike_at_every_scalar` already holds the property on one such fillet in the slow set. The five fillets that still escalate have their own row (`five-fillets-past-the-spine-token-hold-a-span-end-chord-escalation-at-sym-at-the-nominal`).
