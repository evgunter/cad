---
id: main-red-the-tours-die-with-two-pips-run-together-refuses-its-fold-at-member-five
kind: issue
title: main red: editor-core the_tours_die_with_two_pips_run_together_builds::each_pip_moved_into_its_neighbour_builds_its_union_and_meets_a_fillets_door refuses the union's fold at member 5 (slow set)
status: closed
opened: 2026-11-28
priority: P1
cost: M
closed: 2026-12-03
pr: 8085
---



Found by the BOXFINISH one-plane lane (`boxfinish/one-plane`, PR 7710's
fix pass, 2026-11-28) running the whole `editor-core` suite with its
slow set. No open row names the test.

**Measured** on main `2abe74440` (the lane's tree after merging main,
with main's `geom-brep/src/plane_eq.rs` and `carrier_eq.rs` restored),
default ε, the gate's profile:
`cargo nextest run -p editor-core --test all --ignore-default-filter the_tours_die_with_two_pips`
fails at `crates/editor-core/tests/the_tours_die_with_two_pips_run_together_builds.rs`
(its `the pips' union builds and names` expectation), at the parameter
value `0.5800000000000001`:

> the fold refused at the step that folds in member 5 (read
> 12cdcd2e6d62): the Boolean op refused: the operands' sections could
> not be joined: every vertex of a hole loop lies on the boundary of
> the piece being divided off, so which piece holds it cannot be
> decided. Recourse: move the geometry

The same message, to the character, with the lane's change applied, so
the one-plane reading does not reach it. Not bisected; the raising site
in the Boolean was not read.

**Done when** the row is green or pinned on its refusal with the row
that holds the cause.

Signed: (BOXFINISH one-plane lane)

## Closed

Held and filed (PR 8085, GREEN U27). Bisected on hosted CI to PR 7414 (`lathe/full-revolve-one-band`, `8b164f8e9c`): its first parent passes and it fails with this message at the default ε. Probe run 47049820759 reads the same message at all three ε, so the test is `test_utils::pinned_red::row` at every ε. The fix is `work/lathe/the-tours-die-with-a-pip-run-into-its-neighbour-refuses-its-fold-at-member-five-since-7414.md` (P1).
