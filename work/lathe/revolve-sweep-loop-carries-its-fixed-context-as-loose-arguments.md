---
id: revolve-sweep-loop-carries-its-fixed-context-as-loose-arguments
kind: issue
title: revolve's sweep_loop and sweep_turn carry the sweep's fixed context as loose arguments under too_many_arguments
status: open
opened: 2026-11-29
priority: P4
cost: M
---



Found by STRUT's sweep for its sibling in extrude
(`extrude-strut-rule-has-three-homes-and-fixed-context-argument-lists`,
which folded extrude's fixed context into one `SweepContext` value and
dropped its three `too_many_arguments` allows).

The revolve carries the same shape:

- `sweep_loop` (`crates/sweep/src/revolve/partial.rs`): 11 arguments
  under `#[allow(clippy::too_many_arguments)]`, noted "the arguments
  are the sweep's fixed context". `frame`, `theta`, `axis_c`, `far`,
  `band` and `tol` travel loose beside the per-loop inputs.
- `sweep_turn` (`crates/sweep/src/revolve/turn.rs`): 10 arguments,
  noted "the sweep's fixed context, as `sweep_loop`'s". `frame`,
  `theta`, `axis_c` and `tol` again.
- `finish_partial` (`crates/sweep/src/revolve/partial.rs`): 9
  arguments under the same allow, noted "one internal call site".

The note is the observation that these are one value built once at the
door. Not fixed by STRUT: the revolve is LATHE's ground, and a context
type there is a signature change across `revolve/` that wants its own
review. Private code; no behaviour change expected.
