---
id: a-generic-refusal-renders-its-scalar-with-braces-at-interval
kind: issue
title: OffsetError::realized and IsoRowError::at rendered their T scalar through Debug, which is brace-shaped at T = Interval
status: closed
opened: 2026-12-17
priority: P4
cost: E
closed: 2026-12-17
---


Found by PR 9505's designers. The prose census's `UNDECIDED` roster could not decide these sites.

## What

`geom_brep::OffsetError<T>`'s `Display` formatted `realized` and
`realized_minor` with `{:?}` (`crates/geom-brep/src/offset.rs:290`, `:302`).
`geom_brep::IsoRowError<T>` formatted `at` the same way
(`crates/geom-brep/src/nurbs_iso.rs:303`). Both impls are generic over
`T: Real`. At `T = Interval`, `Interval`'s derived `Debug` is
`Interval(DInterval { .. })`, which carries the field brace `" { "`. That is
the fingerprint `pncad-py`'s `typed_err` asserts against on every raise.
`topo::ReplaceFaceError<T>` (`replace_face.rs`) and `topo::shell`'s wall
sentences (`shell.rs`) rendered their `T` fields the same way.

## Was it reachable through the binding?

No, as far as I can find. The binding's route to these errors is `topo`'s
offset doors. `topo::replace_face` and `topo::offset_axial` call
`geom_brep::offset_surface` and `iso_boundary_row` on the body's own
`Surface<f64>`. `ReplaceFaceError::Offset` therefore carries
`OffsetError<f64>`, and `f64`'s `Debug` has no brace. The `Interval`
instances are built only by tests: `nurbs_iso`'s enclosure row and
`interior_iso_review`. The hazard was latent. It would have fired the day
an interval lane surfaced one of these errors to a raise.

## Closed

2026-12-17, by branch `ciw/prose-no-debug` (PR 9505 point 2). Each
generic scalar is now rendered through `geom_core::prose::computed`, its
`Told` reading in the canonical notation. A value reads as one number and
an enclosure as its two ends, with no brace. `scripts/gates/prose-no-debug.sh`
now refuses any `{…:?}` in a renderer.
