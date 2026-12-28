---
id: a-vectors-part-square-to-an-axis-is-spelled-as-a-triple-product-by-hand
kind: issue
title: A vector's part square to a unit axis, a × (v × a), is spelled by hand in ten modules
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Found by the reviews of PR 11045, which added one of them. `Vec3::reject_from`
(`crates/geom-core/src/linalg/vec.rs`) is the same triple product over
`|a|²`, and no home reads it for an axis known to be unit. Each spells
`a × (v × a)`:

- `crates/topo/src/census.rs` `off_axis`, over a span's direction;
- `crates/topo/src/lean.rs` `off_axis`, the same function under the same name;
- `crates/topo/src/cover.rs` `carrier_crests`, inline;
- `crates/topo/src/boolean/section_cert/square_search.rs`, twice;
- `crates/topo/src/boolean/section_cert/cone_search.rs` `across`, which says
  that it is the oracle's own on purpose;
- `crates/geom-brep/src/curve_face/carrier_distance.rs` `run_on_curve`, a
  closure;
- `crates/geom-brep/src/pair_section.rs` `perp`, and
  `pair_section/winds.rs`, `pair_section/gap.rs` `flat`;
- `crates/geom/src/curves/conic/polynomial.rs` `across`.

Sweep: `\.cross\([a-z_.()*& ]+\.cross\(` over `crates/*/src`. It cannot see one
split over two statements.

**Fix:** a reading on `UnitVec3` for the part of a vector square to it, with no
division, and these repointed. Dividing by `|a|²`, as `reject_from` does, moves
the last place and widens an enclosure, so it is not a drop-in.
