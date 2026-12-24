---
id: a-run-classed-by-its-short-leg-refuses-as-a-certification-defect
kind: issue
title: A revolve reads a run's wall kind off its first leg alone, so a run whose short end leg reads a cylinder refuses at the certificate
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P3
cost: E
---

Found checking whether a collinear run classed by its first segment is
reachable, for `coincide/a-proof-answers-for-its-zeros`.

`crates/sweep/src/revolve/runs.rs` `collapse_runs` gives a run the wall
its first segment was classified as (`cls.walls[run[0]]`), first in swept
order. The radial difference of that one leg decides cylinder against
cone (`axis.rs`, `ClearanceDecision::LineRadial`), so a leg short enough
reads Zero where the whole run's difference is far past the band.

Built at `f64`, ε 1e-9: a ring `ρ ∈ [1/2, 1]`, `y ∈ [0, 1]` whose outer
side starts at `(1, 0)` and leans out by `dr/dy`, drawn as one leg of
length `1 − dy` and a `continue_to` its top end.

- `dy = 1e-3`, `dr = 0.9e-9` (the side ends 9e-7 out): the short leg is
  the swept run's first, the wall is a cylinder of the top's radius, and
  the revolve refuses: "an Euler operation refused: edge 5v1's description
  does not certify: the residual against one of the edge's surfaces at
  sample 0 definitely exceeds the tolerance band".
- the same side with the short leg at the other end builds, a cone.

No wrong body comes of it: the certificate refuses. But a valid profile
is refused in words that offer nothing, and which end is short decides it
([intrinsic.contingent]).

**Done when** a run is classified over its own two ends, and both orders
build the cone. `a-near-collinear-kink-on-a-full-revolve-refuses-as-a-kernel-defect`
is a neighbour, with a kink and not one carrier.

## Closed (2026-12-24, tracker clean-up): merged into `a-near-collinear-kink-on-a-full-revolve-refuses-as-a-kernel-defect`

One change would do both; what this row asks for is carried under its own heading in `a-near-collinear-kink-on-a-full-revolve-refuses-as-a-kernel-defect`.
