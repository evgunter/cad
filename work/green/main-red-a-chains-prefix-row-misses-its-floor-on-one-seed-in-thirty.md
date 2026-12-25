---
id: main-red-a-chains-prefix-row-misses-its-floor-on-one-seed-in-thirty
kind: issue
title: Main red on one seed in thirty: no_prefix_of_a_chain_that_replays_is_wrong draws fewer prefixes than its floor
status: open
opened: 2026-12-25
priority: P1
cost: E
---

`crates/profile/tests/chain_shape_random.rs`,
`no_prefix_of_a_chain_that_replays_is_wrong` draws 4,000 chains at a seed of
the run's own and asserts that at least 200 prefixes of loops (one in twenty)
were read. The count of loops lands under it by chance: over 600 runs on main
at `50bf234ecb`, each at a fresh seed, 21 failed (7 of 300 at an ε of 1e-6,
14 of 300 at 1e-9), all on the loops' count, 170 to 199. No run found a wrong
prefix.

Seen in the hosted run of PR 10953 at 1e-6: `[195, 778] prefixes of loops and
of paths over 4000 chains`.

**Done** when the floor is clear of the count's spread, or the generator
reaches loops more often, so that a red means that the generator changed.
