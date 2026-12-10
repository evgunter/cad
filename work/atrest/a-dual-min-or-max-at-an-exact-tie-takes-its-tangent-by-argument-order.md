---
id: a-dual-min-or-max-at-an-exact-tie-takes-its-tangent-by-argument-order
kind: ruling
title: f64 Dual min/max at an exact value tie keep the first argument's tangent, so a tied fold's sensitivity follows argument order
status: open
opened: 2026-12-09
priority: P2
pr: 8890
branch: atrest/ev-dual-tie-right-derivative
---


Raised by the design fork on PR 8797 (`link-lowest-on-freezes-its-candidates-so-a-dual-sensitivity-through-a-tie-drops-a-term`). DESIGN `[scalars]` ("`Dual<Interval>` semantics") fixes f64 kink tangents as "branch-consistent with the value channel (abs′(0) = +1, ties keep self)". At an exact value tie the value takes no branch, so `min`/`max` keep the first argument's tangent, and every fold over tied values reports a sensitivity picked by argument order: face order in `topo::Link::lowest_on`, edge orientation in `face_reads_edge`'s `start.min(end)` (`crates/editor-core/src/eval/measure.rs`). Generic code may not compare tangents, so no site can pick the right derivative itself.

The question for Ev is the `[ev]` PR that carries this row. Ev asked for both one-sided derivatives (#8890, 2026-12-10), so it is now option (a): an f64 tangent carries two lanes (left and right slope); `min`/`max` at a tie take the lesser/greater per lane; the stackup reports both; `abs` at 0 takes `max(x, −x)`'s rule, (−|left|, |right|), with no exception (Ev, #8890, 2026-12-10, asked why `abs` had one).

## Done when

Ev has ruled. If yes:
- an audit of `geom-brep`'s generic `Dual` users is done;
- a timed stackup pass measures the cost;
- `geom_core::dual`'s f64 tangent carries two lanes with the tie rules;
- the stackup reports both sides at a kink;
- the tests that pin "ties keep self" are re-baselined (`dual.rs` `min_max_ties_keep_self_and_derivative_follows`, `review_m0_pr5::f64_kink_semantics`);
- `Link::lowest_on`'s order picks become plain folds;
- in the same change, the link sites that build a signed distance as a magnitude and re-sign it are rewritten to compute the signed value directly: `Link::wedge`'s `plane = m.dot(q - c).abs()` and `crossing`'s `±oq.abs()` (`crates/topo/src/link.rs`). Under the uniform `abs` rule, those sites would report a kink at exact contact that the geometry does not have. The sweep for other `abs`-then-re-sign sites is part of the same change.

Follow-ons get their own rows: jumps, and a norm at zero as its own operation.
