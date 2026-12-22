---
id: directions-parallel-and-the-cylinder-offset-take-unit-directions-by-prose
kind: issue
title: geom-brep directions_parallel and carrier_eq's cylinder offset take unit directions by prose; two callers hold no witness
status: open
opened: 2026-12-09
priority: P3
cost: M
---


## What

Found by the sweep on the PRs for `measure-carrier-holds-a-unit-chart-normal-by-prose` and `tangent-perp-takes-an-unchecked-unit-direction` (2026-12-09, main `f1ad5e4675`). These belong to the same class as those rows: a function boundary whose doc calls a direction unit while its type is a bare `Vec3`.

- **`geom_brep::directions_parallel`** (`crates/geom-brep/src/carrier_pose.rs`) says "two unit directions" and decides `Margin::levered(a.cross(b).norm(), arm)`. A non-unit input scales that margin silently. It has four callers:
  - `editor-core` `eval/measure.rs` `parallel` holds `UnitVec3`s since the measure row's PR and strips them at this door.
  - `intersect.rs` `plane_plane_section` reads `frame.axis()`. `axis_unit()` is right there, so this caller is mechanical.
  - `carrier_pose.rs` `carrier_pose`'s plane arm reads `Posed::Plane`'s `OutwardNormal::vec()`. `OutwardNormal` is not a witness: some of its mints are gradients, `normalize()`d. Its doc calls the plane's outward normal unit by prose.
  - `topo/src/boolean/vtxfac.rs` (the two caps' coplanarity) reads `NodeCorner::Cap`'s `Vec3`, built from a star sector's `StarFace::Tangent(OutwardNormal)`, so it also holds no witness.

  The last two hold no witness, so taking one at the door means either minting at those reads (a band and a site name) or giving `Posed::Plane` the chart normal as a `UnitVec3` beside the sense bit. Of those two, the `Posed::Plane` change is the cheaper one: `measure.rs` `posed` is its only producer outside tests, and it already holds the witness.
- **`carrier_eq.rs` `perpendicular` / `cylinder_offset` / `cylinder_datum` / `cylinder_data`**: "`v`'s part perpendicular to the unit `axis`", `v − a(v·a)`, and `a1.cross(a2).norm()` levered as the tilt margin. Its callers (`cylinder_data`'s at `:498`, `cylinder_datum`'s at `:715`, `cylinder_offset`'s at `:965`) hold `UnitVec3` axes and strip them with `.get()` at the call. That half is mechanical: change the parameter type and stop stripping.

The bits do not change. The defect is in the type: a direction whose length was never decided can reach a levered margin, so the margin rests on a property the type does not hold.
