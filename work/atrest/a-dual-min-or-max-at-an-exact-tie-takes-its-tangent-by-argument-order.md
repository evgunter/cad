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

The question for Ev is the `[ev]` PR that carries this row: should `min` take the lesser tangent and `max` the greater at an exact tie (the right derivative), with `abs′(0) = +1` kept until the link's contact offset is read signed?

## Done when

Ev has ruled. If the ruling is yes, an audit of `geom-brep`'s generic `Dual` users finds no site that relies on a tie keeping its first argument's tangent, `geom_core::dual`'s f64 `min`/`max` tie arms change, the tests that pin the old rule are re-baselined (`dual.rs` `min_max_ties_keep_self_and_derivative_follows`, `review_m0_pr5::f64_kink_semantics`), and `Link::lowest_on`'s order fallback becomes a plain `T::max`.
