---
id: a-duals-gather-derives-the-verdicts-its-finished-arrivals-hold
kind: issue
title: A dual's gather derives the tier-3 verdicts its finished arrivals hold, where the plain build carries them
status: open
opened: 2026-12-19
priority: P3
cost: M
---


## The finding

Found by the switch's finish-count row
(`editor-core` `a_dual_builds_gate_refuses_where_its_record_does::a_dual_build_runs_its_plain_builds_finishes`).
At a certifying scalar a `⊔` over finished arrivals carries their
tier-3 verdicts into its gate (`topo::Assembled::graft_finished` →
`keep`, `FinishedBody::kept_verdict`; `AtRestBody::validate_assembled`
derives only where `Arrivals::carries` fails). At a dual the arrival is
the pair (`topo::OverBase`), whose `kept_verdict` is `None`: a verdict
is a base-scalar value (`KeptVerdict<T>`), and a dual graft's
`Arrivals<Dual<T>>` holds `KeptArrivals<Dual<T>>`. So the dual's graft
carries nothing, `over_base::copied_assembled` hands the base gate
`KeptArrivals::Derived`, and the base derives every arrival's tier 3 again. The
corpus meets it once: `cut_cylinder` runs 4 finishes at `Dual64`
against 3 at `f64` (at an `Interval` base no `⊔` carries, since a box
leaf is not finished, so the counts agree).

It is a cost, not a soundness gap: the derived verdict is the base's own
over the same bits.

## Asks

Carry the arrivals' base verdicts through a dual graft: `Arrivals` at a
dual holding the base's `KeptArrivals<T>` (keyed by the same keys, moved
by the base's crossing of the motion), handed to the base's gate by the
copy. Then drop `DERIVED_AT_A_GATHER` from the row.
