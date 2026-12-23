---
id: the-cone-fuzz-calls-a-drawn-cone-a-fixture-defect-at-seed-0x951e080a1758fb21
kind: issue
title: The link cone fuzz reads drawn cone 0 at seed 0x951e080a1758fb21 as bounding no one material (a fixture defect): the closed thin-material row's class, again
status: open
opened: 2026-12-16
refs: [the-cone-fuzz-calls-a-drawn-cone-a-fixture-defect-at-seed-0x91772ce9534bf9d6]
---


## Finding

Filed by EMBEDWALK (`embedwalk/lune-column`, its slow-set probe of
`topo`, hosted `probe.yml` run 49897011967, 2026-12-16).
`link::cone_fuzz::the_consumers_paths_never_contradict_the_exact_oracle`
(`crates/topo/src/link/cone_fuzz.rs`, its assertion near `:2689`) went
red at `CAD_FUZZ_SEED=0x951e080a1758fb21 CAD_FUZZ_EFFORT=1`:

```text
ε 1e-6, cone 0, split: the drawn cone bounds no one material (a fixture defect)
ε 1e-6, cone 0, conic: the drawn cone bounds no one material (a fixture defect)
```

The branch changes only the one-chart reading of two faces of one
sphere (`clearance::one_sphere`, `injective::SphereChain`), which the
link fuzz does not reach, so this is a seed the fuzz drew. It is the
message of the closed row
`pickup/the-cone-fuzz-calls-a-drawn-cone-a-fixture-defect-at-seed-0x91772ce9534bf9d6`
(PR 9326: `one_material` re-reads at a tenth of its step, down to
`MATERIAL_FLOOR`), on a new seed. Not replayed on main.

## Owed

Replay the seed on main; fix the one-material check or the draw, as
that row did, and pin the seed as a deterministic row.
