---
id: parameter-span-levered-sites-outside-period-decide
kind: issue
title: Four parameter gaps cross to metres through Margin::levered outside Period::decide
status: closed
opened: 2026-10-26
closed: 2026-12-24
priority: P3
cost: E
---


Split from PR 5724's review (`pred/turn-rule-follow-ups`). That branch
moved every `Period::decide` caller's parameter gap onto
`Margin::metered`. A parameter span or gap crosses to metres through the
rate pair (`Margin::metered`/`metered_sup`; `Margin::levered`'s own doc,
`crates/geom-core/src/predicate.rs:692`), but the `.decide(` sweep could
not see sites that call `decide` on a `Margin::levered` of a parameter
difference directly. The review named five; read one by one:

- `crates/topo/src/offset_axial.rs:2706` `offset_axial_edge_window`:
  `Margin::levered(span, floor)`, `span = t1 − t0` and `floor` the
  carrier's `param_speeds` floor (`:2686`). A forward-span claim, so
  `Margin::metered(span, InfSpeed::new(floor))`; bit-identical.
- `crates/geom-brep/src/props/curved.rs:4551` `props_torus_pieces_meet`
  and `:5261` `props_meridian_pieces_meet`: a gap between two pieces'
  parameters levered by the torus's minor radius, decided `Zero` (a
  within claim, so the sup door). On a meridian piece the tube angle's
  rate is the minor radius exactly. At `:4551` the pair may be two `Rim`
  pieces, whose parameter is the azimuth, moving at `ρ = R ± r`, not
  `r`. That looks like a wrong lever as well as a wrong door; it is read
  at `exact_band()`, so no verdict should move, but the lever should be
  checked.
- `crates/topo/src/boolean/ops.rs:7009`–`:7015` `bool_sphere_cut_span`:
  `t1 − t0` and `theta − end`, a circle arc's parameter, levered by its
  radius `cr`. That is the exact rate, so `Margin::metered` (forward and
  interior claims); bit-identical.
- `crates/topo/src/boolean/sectors.rs:2526` `bool_cone_arc_span`: **not
  a parameter**. `span = |p̂ × b̂|` is a sine of unit vectors, a
  dimensionless `x` that `Margin::levered` exists for. Legitimate; no
  change.

**2026-11-01 (ONEREAD, PR 6247):** `bool_cone_arc_span` is retired with `sectors::arc_side`. The vertex-vertex rows' direction readings now live in `link::Cone` (`link_arc`, a point's distance from a plane, not a levered sine).

Moved from PREDTAIL to HONEONE on 2026-11-02, by `git mv`, when PREDTAIL merged into HONEONE: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so the two came in under one budget.

## Closed (2026-12-24, tracker clean-up): fixed

Every listed site now crosses through the rate. `ReplaceFaceRead::MovedEdgeRun` (the axial door's window, now one reading for the three offset doors), `TorusFaceRead::PiecesMeet` and its meridian sibling, and both `BooleanOpsRead::SphereCutSpan` reads (`crates/topo/src/boolean/ops.rs`) use `Margin::metered`, and `bool_cone_arc_span` is retired. What stays is the row's own aside that a gap between two rim pieces is metered at the minor radius; it is read at `exact_band()`, where the row already says no verdict moves.
