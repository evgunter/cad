---
id: an-untyped-uncertainty-value-refuses
kind: issue
title: step-import: an uncertainty written as a bare number, without LENGTH_MEASURE, refuses the file
status: open
opened: 2026-12-23
priority: P2
cost: E
---

Found by a sweep of 101 third-party STEP files (2026-12-23, PR 9928's importer, ε 1e-9, optimised build): 47 imported and 54 refused.

Three files write `UNCERTAINTY_MEASURE_WITH_UNIT((0.00001, #1, …))` with no
`LENGTH_MEASURE(…)` around the value:

- `KittyCAD/modeling-app` @ `b865de041727`, `rust/kcl-python-bindings/files/cube.step` (zoo.dev; MIT; sha256 `c15543438e7f`)
- `KittyCAD/modeling-app` @ `b865de041727`, `rust/kcl-lib/tests/kcl_samples/multi-axis-robot/exported_step.step` (zoo.dev; MIT; sha256 `31e6c3069fdf`)
- `usnistgov/engineering-design-models` @ `dc4ed1c352bf`, `models/STEP/tmountop20/tmountop20.step` (EDS - UNIGRAPHICS 10.5; US-Gov PD as asserted by NIST; sha256 `21f58e0434fc`)

The schema wants the type, so the files do not conform. But the value's
unit is a length unit, so there is one reading of it. With the value typed
by hand the Zoo cube imports. Accept it where the unit resolves to a
length.

## Read 2026-12-26 (nothing run)

The refusal is one pattern: `Resolver::uncertainty_value`
(`crates/step-import/src/entities.rs`) matches `[Value::Typed(measure, inner), unit_ref, ..]`
and answers `MalformedRecord` for anything else. The unit check that this row
asks for is already in the same function, after it: `length_factor` on the
unit, else `UnsupportedUnit`. So a bare value can take the same path, with
`as_real` reading it, and a non-length unit still refuses. A value typed as
another measure is a separate arm and stays refused.
