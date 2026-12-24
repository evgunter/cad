---
id: a-wedge-refusals-verb-mapping-is-written-five-times
kind: issue
title: WedgeRefusal's mapping onto a verb's refusal is written five times across the sweep doors
status: open
opened: 2026-12-06
priority: P4
cost: E
---


## Finding

`geom_brep::WedgeRefusal` has two arms: `InBand(escalation)`, which
becomes the verb's sliver refusal, and `Mixed(mixed)`, which becomes the
verb's `SmoothJoinRefuted { edge, mixed }`. The two-arm match turning it
into a verb's refusal is written five times:
- `crates/sweep/src/extrude.rs`, `join_refused` and `rim_refused`;
- `crates/sweep/src/revolve/partial.rs`, `join_refused`, and
  `finish_partial`'s cap-rim closure;
- `crates/sweep/src/path_sweep.rs`, the cap-rim closure in `path_sweep`.

Each lands on a different error type, so one home needs either a small
trait each verb's error implements (sliver at a vertex, sliver at a rim,
smooth join refuted) or a constructor table handed to `swept`. The
copies agree today. A third arm on `WedgeRefusal` would have to be added
five times.

Found by the dual review of PR 8475 and filed rather than fixed there.

Signed (PYDOOR chain-sweep lane, PR 8475).

- 2026-12-24, tracker clean-up: P4, from P3: it improves the code or its own guards, and no caller meets it.
