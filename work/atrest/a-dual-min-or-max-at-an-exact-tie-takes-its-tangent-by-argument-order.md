---
id: a-dual-min-or-max-at-an-exact-tie-takes-its-tangent-by-argument-order
kind: ruling
title: f64 Dual min/max at an exact value tie keep the first argument's tangent, so a tied fold's sensitivity follows argument order
status: closed
opened: 2026-12-09
priority: P2
pr: 8890
branch: atrest/ev-dual-tie-right-derivative
closed: 2026-12-10
---


Raised by the design fork on PR 8797 (`link-lowest-on-freezes-its-candidates-so-a-dual-sensitivity-through-a-tie-drops-a-term`). DESIGN `[scalars]` ("`Dual<Interval>` semantics") fixes f64 kink tangents as "branch-consistent with the value channel (abs′(0) = +1, ties keep self)". At an exact value tie the value takes no branch, so `min`/`max` keep the first argument's tangent, and every fold over tied values reports a sensitivity picked by argument order: face order in `topo::Link::lowest_on`, edge orientation in `face_reads_edge`'s `start.min(end)` (`crates/editor-core/src/eval/measure.rs`). Generic code may not compare tangents, so no site can pick the right derivative itself.

The question for Ev is the `[ev]` PR that carries this row. Ev asked for both one-sided derivatives (#8890, 2026-12-10), so it is now option (a): an f64 tangent carries two lanes (left and right slope); `min`/`max` at a tie take the lesser/greater per lane; the stackup reports both; `abs` at 0 takes `max(x, −x)`'s rule, (−|left|, |right|), with no exception (Ev, #8890, 2026-12-10, asked why `abs` had one).

## Done when

Ev has ruled.

## Closed

Ev ruled on #8890 (2026-12-10, "looks good!") after asking for both one-sided derivatives and dropping the `abs` exception. An f64 tangent carries left and right slopes; `min`/`max` at an exact tie take the lesser/greater per lane; `abs` at 0 is (−|left|, |right|); DESIGN `[scalars]` carries the clause. The work is `an-f64-dual-tangent-carries-left-and-right-slopes`.
