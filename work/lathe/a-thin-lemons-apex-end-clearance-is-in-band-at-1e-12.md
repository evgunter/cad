---
id: a-thin-lemons-apex-end-clearance-is-in-band-at-1e-12
kind: issue
title: revolve: a thin lemon's apex-end clearance reads in band at ε 1e-12 and refuses SliverAxisClearance ApexEnd
status: open
priority: P3
cost: M
opened: 2026-12-07
---


## What

The lemon of half-length 1 profiled by one arc of bulge `0.002` from
`(0, −1)` to `(0, 1)` and back down the axis, revolved whole or by
`π + 0.5`, refuses at ε `1e-12` at the revolve door:

```
SliverAxisClearance { loop_index: 0, segment_index: 0, decision: ApexEnd,
  source: Indeterminate { margin: 4.718003765447065e-12,
  band: Band { zero: 1e-12, escalate: 1e-11 }, predicate: "axis_arc_apex_end" } }
```

The same lemon builds at ε `1e-9` and `1e-6`, and the bulge `0.02`
lemon builds whole at `1e-12`. The apex-end margin is the arc's
clearance from the axis near its end on it
(`crates/sweep/src/revolve/mod.rs:920`), and at this bulge it lies
inside the band. Measured on `tesslane/rectangle-faces` (unit 6) at
head `1b4433d267`; pinned there by
`crates/mesh/tests/a_thin_lemons_poles_are_its_rows.rs` `lemon`, which
stands the row down on exactly this refusal at `1e-12` and is red on
any other.

## Question

Whether an arc whose both ends are on the axis decides its apex end
from the endpoints (exactly on the axis) rather than from a margin
read near them, so a thin lemon is a spindle at every ε; or whether
the in-band refusal is the answer and the row is the escalation's
recourse text. Adjacent: `revolve-wall-kind-escalates-in-band` (the
Line arm's in-band refusal under D3).
