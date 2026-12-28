---
id: a-pinned-fuzz-witness-reads-the-environments-seed
kind: issue
title: Two envelope-lemma guard rows draw their witness from CAD_FUZZ_SEED, so a set seed replaces the draw that makes them guards
status: open
opened: 2026-11-23
priority: P3
cost: E
refs: [7442]
---



Found by `oneround/readings-not-levers` (PR 7442) and confirmed by its review (finding m5).

## What

`crates/geom-brep/src/pcurve_cache/envelope_lemma_fuzz/projected.rs` holds two rows named as pinned witnesses:

- `pcurve_cache::envelope_lemma_fuzz::projected::a_line_near_a_ruling_pinned_where_the_frame_cost_refuses` (assertion at `projected.rs:1526`)
- `pcurve_cache::envelope_lemma_fuzz::projected::a_carrier_on_its_chart_pinned_where_the_frame_cost_refuses` (assertion at `projected.rs:303`)

Each fails with `pinned to escalate pcurve_envelope at Interval on some draw at ε 1e-12; none did` when `CAD_FUZZ_SEED` is set in the environment:

| `CAD_FUZZ_SEED` at ε 1e-12 (`ci` profile, geom-brep) | result |
|---|---|
| unset | both green (also hosted CI's 1e-12 row on PR 7442) |
| `12345` | both red, on PR 7442's head and on its merged bases alike |
| `1` | one of the two red |
| `999` | both green |

So the witness is a draw, and the environment's seed replaces the draw it was pinned on. A lane that pins every fuzzer for a differential (`CAD_FUZZ_SEED=…`, as the `oneround` units do) reads two reds that are no defect of the kernel.

## Done when

A row that asserts a pinned witness draws from its own fixed seed whatever the environment says (the env override is for the counterexample searches beside it), or the witness is written down as a static fixture (`docs/prompts/implementer-discipline.md` §8: a witness you can write down is not searched for).

## Note (2026-12-14, CONIC orchestrator, measured while settling PR 9238)

`a_carrier_on_its_chart_pinned_where_the_frame_cost_refuses` is now red at
ε 1e-12 with `CAD_FUZZ_SEED` unset, on main alone (56d8856e91, the default
nextest profile, `projected.rs:316`, the message above). It is in the slow
set, which hosted CI runs at the default ε only, so no CI leg runs it at
1e-12 and the table's "unset: both green" no longer holds for it. Its
companion `a_line_near_a_ruling_pinned_where_the_frame_cost_refuses` is
still green there. `projected.rs` is unchanged since e31690767a (2026-12-03),
so the draw it pins moved under it.

**2026-12-23 (`pcert/mirrored-images`).** The two rows are now
`a_line_near_a_ruling_certifies_where_a_frame_squared_twice_refuses` and
`a_carrier_on_its_chart_certifies_where_a_frame_squared_twice_refuses`,
and assert that every draw certifies. An environment's seed can no
longer red them, but it still replaces the draw that makes them a guard.

## Clean-up (2026-12-24)

Retitled to what the 2026-12-23 note leaves.
