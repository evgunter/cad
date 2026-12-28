---
id: main-red-at-random-the-cone-fuzz-calls-a-cone-of-seed-0996-a-fixture-defect
kind: issue
title: Main red at random: the cone fuzz still draws a cone that its one-material check calls a fixture defect
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P3
cost: E
---


`topo boolean::cone_fuzz::the_consumers_paths_never_contradict_the_exact_oracle`
(`crates/topo/src/boolean/cone_fuzz.rs`) went red once in hosted CI on
PR 11100, 2026-12-26, with `CAD_FUZZ_SEED=0x0996eecca802a43e CAD_FUZZ_EFFORT=1`:

```
ε 1e-6, cone 1, split: the drawn cone bounds no one material (a fixture defect)
ε 1e-6, cone 1, conic: the drawn cone bounds no one material (a fixture defect)
```

`one_material` asks the exact oracle alone, so the kernel is not in the
reading, and the PR changes nothing that it calls. Not replayed on main, and
the cone was not looked at. The same message was closed once, for a sliver
piece (`the-cone-fuzzs-one-material-check-steps-past-a-sliver-piece`): either
the step is still too long for this cone, or the generator drew a bad one.
Filed by PERF.

## Closed (2026-12-26): a duplicate of `the-cone-fuzz-draws-a-cone-bounding-no-one-material-at-a-seed`

The same test and the same message at another seed. That row
(`work/splitdoor/`, open, P2) collects these seeds, and two rows like this
one were merged into it on 2026-12-24. This row's seed,
`CAD_FUZZ_SEED=0x0996eecca802a43e CAD_FUZZ_EFFORT=1` (`ε 1e-6, cone 1`,
split and conic), was not copied there by this pass: replay it with that
row's others. By reading (nothing run), `one_material` in
`crates/topo/src/boolean/cone_fuzz.rs` already re-reads at a tenth of its
step down to `MATERIAL_FLOOR` (1e-10), so this seed is one of those that
row says went red after that change.
