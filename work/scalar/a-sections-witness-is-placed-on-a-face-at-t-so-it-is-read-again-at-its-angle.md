---
id: a-sections-witness-is-placed-on-a-face-at-t-so-it-is-read-again-at-its-angle
kind: issue
title: A section's witness is placed on a face at T, so the ruling sweep's point is read again at its angle
status: open
opened: 2026-12-25
parent: from-computed-claims-a-zero-tangent-at-a-dual
priority: P1
cost: M
---

Found by `the-ruling-sweep-reads-its-cells-at-t-and-hands-out-selections-as-t-points`. The rule is DL5.2 and DL5.3 (`crates/geom-core/README.md`).

The ruling sweep (`crates/geom-brep/src/pair_section/ruling.rs`) runs on the value channel and chooses a witness for each component, a place. `SectionComponent::witness` is a `Point3<T>`, so `Chosen::on` reads the witness's ruling again at `T`, and `Cell::chosen` enters the angle there as if it stood still. That is the sweep's one `from_computed` mark. The same step gives a cone pair's touch its point.

**Why the field is still at `T`.** One reader holds its geometry at `T`: the section guard in `topo` (`boolean/section_cert.rs`, `certify_section_pair`) places the witness, and a lone point's `Section::touch`, against the two faces, by `ops::place_witness` and `contain::placement_on_carrier` over a `Body<T>`. Every other reader decides which marched branch holds the point, or starts an `f64` march from it, and reads values.

**The shape.** The placement is a finding, so by DL5.3 the base's own code makes it: `place_witness` asks the operand's body at `T::Value`, with the same face key, and `witness` becomes a `Point3<T::Value>`. At every scalar but a dual that body is the operand itself. A dual's finished operand holds its base's finished body (`topo::OverBase::base`), copied key for key.

**What stands in the way**, by reading:

- `boolean_door` (`boolean/ops.rs`) is the last to hold the finished pair. From `boolean_pipeline` down, the operands are `Indexed` or `&Body<T>`.
- An operand of several solids is read as a clone with its solids merged (`one_solid`), and a sphere extent or an interior loop clones both operands, cuts them in and re-enters the pipeline (`reenter_cut_in`), where the guard runs again. The cut bodies hold faces the finished base does not. The base needs the same cut made on it, or the cut body copied out (`copy_out::copied_out`), which certifies every record again.

Before building: whether a dual reaches the guard with a swept pair in any row. If one does, its decision log is compared before and after; both decide on values, so the verdicts should not move.

`point_touch.rs` calls `place_witness` too, and owes nothing: its point is a closed form of the two carriers (`Form::at`), so it has a true tangent. A guard that asks the base body has to take that point's value.
