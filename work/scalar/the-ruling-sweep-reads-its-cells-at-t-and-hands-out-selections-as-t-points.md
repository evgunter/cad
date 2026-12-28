---
id: the-ruling-sweep-reads-its-cells-at-t-and-hands-out-selections-as-t-points
kind: issue
title: The ruling sweep reads its cells at T: its witnesses and cut ends are selections that public fields type as points of the model
status: closed
opened: 2026-12-24
parent: from-computed-claims-a-zero-tangent-at-a-dual
priority: P1
cost: M
closed: 2026-12-25
pr: 11077
---


Found by `scalar/a-place-enters-as-a-place-2`, reading `crates/geom-brep/src/pair_section/ruling.rs` `Cell::new` for `a-place-read-inside-a-reading-held-at-t-needs-the-reading-on-the-value-channel`. The rule is DL5.2 (`crates/geom-core/README.md`).

`Cell::new` enters a cell's two end angles as `T`, and everything the sweep reads over a cell is held at `T`. Most of it ends in a sign. Two things leave as points typed `T`, on public types, and each claims that a point the sweep chose stands still:

- `Swept::witness` becomes `SectionComponent::witness`;
- `End::Cut`, through `Swept::cut_ends`, becomes `SectionComponent::cut_ends`.

A third, `Nodes::end` (`pair_section/cones.rs`), leaves as a `NodeEnd`: a node's index, a line and a sense, so a selection already.

**The readers, each traced to its end.** None stores the point:

- `PairSection::matched` and `ended_by` (`pair_section.rs`): which marched branch holds the point.
- `PairSection::seeds` (`pair_section.rs`): the points a march starts from. The marches take `&[Point3<f64>]` (`ssi.rs`, `march_seeds`).
- the image of a section moved from `f64` (`pair_section.rs`, the `component` closure that maps `witness` and `cut_ends`): writes the fields again.
- `topo/src/boolean/section_cert.rs`: `Component::witness`, placed against the two faces (`place`), and a lone point's `Section::touch`, placed the same way.

**The unit.** `Cell`, `Iv`, `V3`, the `Ruled` lanes and the sweep run at `T::Value` over the surfaces' `value_view()`, `Cell::new` enters its ends by `from_place` at a listed step, and `SectionComponent::witness` and `cut_ends` are `Point3<T::Value>`. The closed-form arms fill the same two fields from points at `T` (`pair_section/cylinders.rs`, `plane_cone.rs`, `pair_section.rs`), and project them. `RuledCone::crossing` reads one cell and stores what it reads, so it leaves this path first: `a-cone-pairs-crossing-is-stored-at-its-found-angle-as-if-the-angle-stood-still`. That row is P2 and this one waits on it, so one lane takes both, in that order.

Cost M: the change is wide in `pair_section` and moves two public field types, and no reader found needs the tangent.

**2026-12-25 (`scalar/the-ruling-sweep-runs-on-the-value-channel`).** The sweep, its cells and `cut_ends` move as the unit says. `witness` does not: the guard's reader above places it on a face of a `Body<T>`, and no body at `T::Value` is at hand there. The sweep hands out the witness with its ruling, which is read again at `T` under one mark, owed to `a-sections-witness-is-placed-on-a-face-at-t-so-it-is-read-again-at-its-angle`.

## Closed by PR 11077 (2026-12-25)

The sweep, its cells and `cut_ends` are at `T::Value`, and a dual cannot be swept: it does not type-check. A touch's point is the closed form of its tangency (`RuledCone::double_root`), with its true tangent. The witness is what is left, in `a-sections-witness-is-placed-on-a-face-at-t-so-it-is-read-again-at-its-angle` (P1).
