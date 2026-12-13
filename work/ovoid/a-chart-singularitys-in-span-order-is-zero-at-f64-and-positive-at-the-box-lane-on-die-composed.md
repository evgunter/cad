---
id: a-chart-singularitys-in-span-order-is-zero-at-f64-and-positive-at-the-box-lane-on-die-composed
kind: issue
title: chart_singularity_in_span decides an edge's end gap Zero at f64 and Positive at the box lane on die_composed's Fillet, so the lanes part there once the Fillet builds at the box lane
status: open
opened: 2026-12-13
priority: P1
cost: E
---


Found by BOXFINISH's lane-partings unit (PR 9112, 2026-12-13). The run:
`boxfinish/spine-token` (`02c71e1250`, PR 8474) merged with the unit's
probes. On main the box lane's Fillet fails at the mint first, so this
difference is not reached there.

With the box lane's Fillet building, `die_composed`'s witness and its
replay on the zero-width box at the nominal part in the Fillet's row,
at entry 16964. `f64` logs `chart_singularity_in_span` Zero (Check);
the box lane logs it Positive.

**The site, read and not traced further.** `geom-brep`'s
`chart_singularity.rs`, `strictly_inside`:
`k_stats::prove("chart_singularity_in_span", gap)` on
`Span::end_gap(t, end, GapMeter::Clear)`. This is
`nearest_on_edge`'s test that a foot lies strictly inside the edge's
interval. A Zero at `f64` means the foot's parameter sits exactly at an
end, which the box lane reads apart from it.

This is not the order the unit repaired (`below`, ledger row F52). That
order chooses what to read, while this is a reading. Which lane reads
the end right is not established. When PR 8474 lands, the parity test
(`crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs`)
pins `die_composed` here (PR 8474 has landed).
