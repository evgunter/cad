---
id: the-trimmed-lanes-inner-rule-carries-its-mode-in-an-empty-slice
kind: issue
title: The trimmed lane's inner rule carries its mode in an empty slice
status: open
priority: P3
cost: E
opened: 2026-12-15
---


Style findings from the FULL review of PR 9339 (head 3d4d670ea3), left
out of that PR. They are not soundness defects: the certificate holds as
written. Line numbers are at that head.

- `crates/geom-brep/src/props/quad/trimmed.rs` ~1553: `InnerRule` says
  which mode it is in by an empty slice ("`nc` is empty" means
  composite), and `exact_v` is tested again in `column`, `column_uu`,
  `slopes`, `weight` and `inner_pieces`. An enum would hold the mode
  in one place.
- The route is decided twice: `reads_transposed` (~2577) and
  `Quotient::of`'s `exact_v` (~995) each recompute "weights constant
  along v" plus the Newton–Cotes window. Today they agree only by
  reading.
- `exact_v` (~970) means two things: weights constant along v, and the
  degree inside the Newton–Cotes window. The doc says so; the name does
  not.
- With weights varying both ways, the integration direction is chosen
  by span count alone. Unchecked: whether a region can refuse
  monotonicity in the chosen direction yet answer in the other. That
  would cost a typed refusal, not a wrong answer.
- `demos/tour/src/lily.rs` `wall_probes` gates on `tol.eps() == 1e-9`
  exactly. At f64, at any other ε above 1e-12 where the union builds,
  the `else` arm's `join_wall` has no matching arm. The tour runs only
  1e-6, 1e-9 and 1e-12, and wall 2 stops 1e-6 first, so this is
  unreachable today.
