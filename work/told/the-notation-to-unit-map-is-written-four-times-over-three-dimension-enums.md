---
id: the-notation-to-unit-map-is-written-four-times-over-three-dimension-enums
kind: issue
title: The notation-to-unit map is written four times over three dimension enums
status: open
opened: 2026-11-20
priority: P2
cost: M
parent: patherror-display-renders-float-noise
---


"Which unit does a value of this dimension read in under this
notation" is written at four sites, over three enums that name the
same three kinds:

- `geom_core::told::Dimension::unit` (`crates/geom-core/src/told.rs`),
  over `geom_core::Dimension` (`Length`, `Angle`, `Dimensionless`);
- `viewer::props::WorkingNotation::unit`
  (`crates/viewer/src/props.rs`), over `editor-core`'s `Dimension`
  (`Length`, `Angle`, `Scalar`, `Count`);
- `viewer::readout::dimension` and `dimension_of`
  (`crates/viewer/src/readout.rs`), from `quantity::UnitQuantity`
  (`Length`, `Angle`, `Scalar`) to `geom_core::Dimension`;
- `quantity::Notation::with` (`crates/quantity/src/notation.rs`), the
  inverse, from a unit to the notation's slot.

`quantity::UnitQuantity` is the one every crate can name
(`quantity` is the leaf). The fold is `Notation::unit(UnitQuantity)
-> UnitDef` in `quantity`, with `geom_core::Dimension` either
replaced by `UnitQuantity` or mapped to it once, and `editor-core`'s
`Dimension` mapped once (its `Count` has no unit and stays its own
arm). Not folded in PR 7229: it renames a public `geom-core` enum
that `profile` and the sweeps' payloads name.
`three-dimensions-do-not-cover-the-sentences-already-in-the-tree`
changes the same enum and should land first or with it.

## Read 2026-12-26 (nothing run)

Whether the four copies still stand: they do not. `quantity::Notation::unit_of` (`crates/quantity/src/notation.rs`) takes a `UnitQuantity`, which is the fold this row proposes, and the readers go through it:
- `geom_core::Dimension::unit` (`told.rs`) is `notation.unit_of(self.quantity())`, with `Dimension::quantity` and its inverse `Dimension::of` the one mapping.
- `WorkingNotation::unit` (`crates/viewer/src/props.rs`) is `dimension.quantity().map(|measured| self.unit_of(measured))`, over `editor_core::Dimension::quantity` (`expr.rs`), which answers `None` for a count.
- `viewer::readout::dimension` is `geom_core::Dimension::of(unit.quantity())`.

Three enums remain, each mapped to `UnitQuantity` once, which is the row's second allowed shape. The row looks done; what is left is to confirm that nothing else was wanted and close it.
