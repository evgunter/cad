---
id: size-radius-ring-sheet-lifted-and-unitvec2-lifted-are-crossing-doors-beside-the-two
kind: issue
title: Size/Radius/HalfAngle/RingTorus/SpindleSheet::lifted take any sealed lift beside their record walk, and UnitVec2::lifted embeds an f64 direction into a dual
status: open
opened: 2026-12-19
priority: P2
cost: M
---


Found by PR 9104's review (the two-doors unit, `boxfinish/two-doors` at `48c54bb062`). Both shapes predate the unit and are left as they were.

**Five public `lifted(&impl Lift<T, U>)` doors** take a lift from any `T` to any `U`:
- `geom_core::Size::lifted` (`crates/geom-core/src/size.rs:160`);
- `geom::Radius::lifted` (`surfaces/radius.rs:289`);
- `geom::HalfAngle::lifted` (`surfaces/half_angle.rs:274`);
- `geom::RingTorus::lifted` (`surfaces/ring.rs:358`);
- `geom::SpindleSheet::lifted` (`surfaces/sheet.rs:343`).

The lift is sealed, so no caller's closure reaches them. But a walk is a lift (`Walk<T>: Lift<T, To>`), so in a shipped build they take:
- the projection's `ValueChannel`;
- the inclusion's `Inclusion<Interval>`;
- the named reads' walks (`LowerEnds`, `Middles`, `PointValues`, `Brackets`, `CertifiedPoints`).

Each is a crossing spelled beside its record's own walk, the two doors' "one spelling" left open at these types. Their callers are their families' walks and rows (21 calls outside tests, nearly all inside `geom`'s surface walks).

**`geom_core::UnitVec2::lifted::<U: PlaneUnitTarget>()`** (`crates/geom-core/src/linalg/unit_vec2.rs:306`) takes an `f64` direction to `f64`, `Interval` or any dual (`PlaneUnitTarget for Dual<T, D>`, `:291`). That is a door embedding `f64` geometry into a dual, which DUAL-DESIGN DL5.2 says none does. Its production callers are profile's test-support `lift_onto` (`validate.rs:962`, `:967`). The rest are `unit_vec2`'s own rows.

**What would close it.**
- The five become crate-private to their families' walks, as `walk_by` is.
- `UnitVec2` crosses by its record map: the projection, and the inclusion at `Interval`. A dual target is test-only (a `fixture_at`).
- `unitvec3-map-scalar-takes-any-closure-so-a-witness-can-be-scaled-off-unit` names `UnitVec2::lifted` as sealed. This row adds that its targets include a dual.
