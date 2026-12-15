---
id: the-cone-fuzz-calls-a-drawn-cone-a-fixture-defect-at-seed-0x91772ce9534bf9d6
kind: issue
title: The link cone fuzz reads two drawn cones at seed 0x91772ce9534bf9d6 as bounding no one material (a fixture defect): the closed sliver-step row's class, again
status: open
opened: 2026-12-10
priority: P1
cost: E
refs: [the-cone-fuzzs-one-material-check-steps-past-a-sliver-piece]
---


## Finding

Filed by EMBEDWALK for NURBS (PR 8913's slow-set probe, run 48656538117,
2026-12-10). `link::cone_fuzz::the_consumers_paths_never_contradict_the_exact_oracle`
(`crates/topo/src/link/cone_fuzz.rs`, `check_corners`) went red at
`CAD_FUZZ_SEED=0x91772ce9534bf9d6 CAD_FUZZ_EFFORT=1`:

```text
ε 1e-6, cone 21, split: the drawn cone bounds no one material (a fixture defect)
ε 1e-6, cone 21, conic: the drawn cone bounds no one material (a fixture defect)
```

The fuzz reads no NURBS patch and no `rect_jet`, which is all the PR
changes, so this is a seed the fuzz drew, not that change. The message
is the one the closed row
`onehome/the-cone-fuzzs-one-material-check-steps-past-a-sliver-piece`
fixed for a sliver piece. Not replayed on main.

## Owed

Replay the seed on main. Then either fix the one-material check, or
fix the draw if the cone really bounds no one material. Pin the seed
as a deterministic row.
