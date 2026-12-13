---
id: a-scalar-crossing-has-three-spellings-and-method-syntax-picks-the-one-that-carries
kind: issue
title: A scalar crossing has three spellings (inherent map_scalar, OverScalar/value_view, MapScalar::crossed_to), and on Surface they disagree on an approximating surface's certificate
status: open
opened: 2026-12-13
priority: P1
cost: M
design: true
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
