---
id: main-red-the-binding-census-does-not-list-mass
kind: issue
title: main red: the binding census finds pncad's Mass and two MassProperties members neither bound nor listed
status: closed
opened: 2026-12-25
priority: P1
cost: E
closed: 2026-12-26
---


The python suite is red on PR 10865 (hosted run 51732722168, job
159925732669), whose diff names neither type:

- `test_binding_census.py`,
  `TestBindingCensus.test_every_curated_name_is_bound_or_listed`:
  `['Mass'] != []`
- `TestBindingCensus.test_every_member_of_a_matched_type_is_spelled_or_listed`:
  `['MassProperties::closed', 'MassProperties::quadrature'] != []`

The two fields are at `crates/topo/src/props.rs:109` and `:114`, and `Mass`
is re-exported at `crates/pncad/src/prelude.rs:642`. That re-export came
with `4fa53156be8` (2026-12-25), which did not touch the census. Main's own
CI does not run the suite for such a change
(`work/green/the-python-job-is-not-seeded-by-the-facade-files-its-census-reads.md`),
so every PR that touches Python or the kernel inherits the red.

**Done when** each of the three is bound, or listed in the census with its
reason. Which is PYDOOR's call.

## Closed

2026-12-26: all three are listed in the census as shapes, each with its
reason (`crates/pncad-py/tests/test_binding_census.py`, `"Mass"`,
`"MassProperties::closed"`, `"MassProperties::quadrature"`). Python reads
the two sums together, as `volume` and `surface_area` with their pads.
