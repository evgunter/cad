---
id: chain-shape-randoms-prefix-floor-is-missed-by-a-seed
kind: issue
title: chain_shape_random's floor on prefixes reached is a twentieth of its chains, and a seed reaches 198 of the 200
status: open
opened: 2026-12-25
priority: P3
cost: E
---

`crates/profile/tests/chain_shape_random.rs`,
`no_prefix_of_a_chain_that_replays_is_wrong`, searches for a counterexample
and asserts at its end that it held at least `chains / 20` prefixes of loops
and of paths. At `CAD_FUZZ_SEED=0x0cc74be47fa24544`, effort 1, it holds
`[198, 687]` over 4000 chains, under the 200, on main at the merge base of
`boxfinish/an-l-whose-inner-wall-moves-is-read` and on that branch alike. No
prefix was wrong. A floor on a stream whose seed varies is a witness search
that can miss (`docs/prompts/implementer-discipline.md`, section 8): it wants
a fixture, or a pinned stream. (BOXFINISH)
