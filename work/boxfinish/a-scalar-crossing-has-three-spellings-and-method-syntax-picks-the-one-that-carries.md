---
id: a-scalar-crossing-has-three-spellings-and-method-syntax-picks-the-one-that-carries
kind: issue
title: A scalar crossing has three spellings (inherent map_scalar, OverScalar/value_view, MapScalar::crossed_to), and on Surface they disagree on an approximating surface's certificate
status: closed
opened: 2026-12-13
priority: P1
cost: H
branch: boxfinish/two-doors
closed: 2026-12-13
---


## Finding

Three ways cross a geometry record from one scalar to another:

1. The inherent `X::map_scalar(lift)` on each geometry family (`crates/geom/src/scalar_lift.rs` and its leaves).
2. `geom_core::value_view::OverScalar::map`, behind `Real::view` and each family's `value_view()`.
3. `geom_core::scalar_map::MapScalar::crossed_to`, the body copy-out's map (PR 8523).

**They disagree on `Surface`.** The inherent `Surface::map_scalar` carries an approximating surface's `OffsetCertificate` verbatim (`ApproxSurface::map_scalar`). The trait drops it: the surface crosses as its spec (`geom::SurfaceImage::Approx`), and its target earns the certificate again.

Until PR 8523 the trait's method shared the inherent name, so `surface.map_scalar(&lift)` resolved to the inherent door and carried the certificate where the trait would not. PR 8523 renames the trait's method `crossed_to`, which closes the silent pick, but three spellings remain.

## The question (design)

Which is the one crossing? What do the other two become: views of it, or retired? Should a crossing that carries a certificate exist at all, given that DUAL-DESIGN DL3's copy-out earns every one at its target?

## The answer (two designers, four rounds, agreed; 2026-12-13)

Recorded on `analysis/design-fork/scalar-crossing`; the program log's
entry of 2026-12-13 says which parts were decided there and which one
is at Ev (PR 9095: where an approximating surface's certificate lives).

**Two doors, the map fixed by the door's type.**
- The **projection** `T → T::Value`: derived by every stored record
  (`MapScalar`, this module). The storing door's proof types may derive
  it too.
- The **inclusion** of stored `f64` geometry at `Interval`: geometry
  only, over a sealed list of targets.
- **No certificate crosses a scalar.** A certificate is earned at its
  target; the same-scalar carries (a move, a remap) are not crossings
  and are named for what they are.
- **The closure-taking `map_scalar` doors go**, with `OverScalar` and
  `value_view` becoming the projection's spelling or retiring.
- **No door embeds `f64` geometry into a dual** (DUAL-DESIGN DL5.2).
  Import's two sites are at concrete `Interval`; `sweep::skin::minted`
  and `rigid_motion::squared_as_stated` are debts of
  `f64-data-left-lifted…`.

**Owed with it.** `impl<X: HoldsNoScalar> HoldsNoScalar for &X` was
added by PR 8523's closing pass for a compile-fail pin's fixture: remove
it and re-make the pin with a fixture that needs no impl outside tests.
`RigidMotion::map_scalar` goes with the closure doors, which closes
`rigid-motion-map-scalar-carries-a-mirror-as-a-rigid-motion` and lets
the gather's handedness guard go.

Cost H: the closure doors have callers across geom, geom-brep, topo,
sweep and editor-core.

## Built (2026-12-13, PR 9104)

The two doors and nothing else:
- the projection, `MapScalar::projected`, derived, over a sealed walk;
- the inclusion, `Included::included::<U: InclusionTarget>`, for `f64` geometry at `Interval`.

The closure doors are gone on every family. `OverScalar`'s one method is the projection, and `crossed_to` is gone.

No certificate crosses: since approx-slot (PR 9197) none is stored in a surface, so an approximating surface projects and is viewed as the approximating surface it is, at the target.

The same-scalar carries are named (the signed-zero fold, an interval net's bracket re-read, `map_approx`'s isometry carry). The narrowing reads are named (`point_values`, `certified_points`, `lower_ends`, `bracket_middles`, `stated_lower_ends`). The certifying lanes' generic bracket read is named too, `read_brackets`, and is owed to `tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it`.

Tests build fixtures through `fixture_at`, which is compiled in test builds only. The census, the measurement and the dispositions are in PR 9104's body.
