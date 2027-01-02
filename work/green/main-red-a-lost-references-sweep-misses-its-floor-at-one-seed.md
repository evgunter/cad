---
id: main-red-a-lost-references-sweep-misses-its-floor-at-one-seed
kind: issue
title: Main red (slow set): the sweep of boxes that lost a reference misses its floor of one in ten at one seed
status: open
opened: 2027-01-02
priority: P3
cost: E
---

`link::passed_reference_rows::a_box_that_lost_a_reference_is_split_and_none_certifies_over_another_class`
(`crates/topo/src/link/passed_reference_rows.rs:343`) is red at ε 1e-9 with
`CAD_FUZZ_SEED=0xfbe5557e35916168 CAD_FUZZ_EFFORT=1`, on main at `430960fb1ae` and on
a tree that holds main of `7be8f2974de`:

> Tally { drawn: 216, certified: 137, differ: 17, by_name: 0 }

The row asks that more than one box in ten lose its reference, and 17 of 216 did.
No box certified over another class, so what failed is the floor on a sampled sweep
and no reading. `docs/prompts/implementer-discipline.md` (section 8) says not to mix
such a floor with a varying seed.

**Done when** the floor stands on a pinned seed, or on fixtures, and the sweep only
searches.
