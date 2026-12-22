---
id: a-conic-height-channel-is-held-as-a-whole-polynomial
kind: issue
title: A conic's height channel is held as a whole ConicPoly: its size, its Debug and the mesh memo's key
status: open
opened: 2026-12-13
priority: P3
cost: M
---


Filed by `conic/chart-image` (PR 9152). A conic's plane chart image holds each channel as `Channel::Along(HeightAlong<T>)`, and `HeightAlong` is `geom::ConicPoly<T>` (`crates/geom-brep/src/pcurve_cache.rs:253`). The channel is minted of degree one, and `check_channels` refuses it above that. The whole polynomial is carried anyway, and three things follow from that.

- **Size.** `ConicPoly` holds a full coefficient table with a bound per coefficient, about 630 bytes. So `Channel`, `Pcurve::Harmonic` and every type that holds them grow. The PR boxed `step-import` `Description::Iso` and the sweep test's `MintPosture::Certified` for clippy's `large_enum_variant`.
- **`Debug`.** A channel prints the whole table. Most of it is zeros and bounds that nobody reads.
- **The mesh memo's key** (`crates/mesh/src/memo.rs:1171`). It keys an `Along` channel by `jet_at(0.0)`'s first three values, a reading of the function, rather than by the numbers the polynomial stores. No wrong answer follows from this (review of PR 9152). Every plane routes planar and never keys pcurves, and two different conics cannot collide because the carrier's stored data are in the key byte for byte. The key should still read what is stored, not what it evaluates to.

**Done when** a conic's height channel is a compact first-degree form (stored constant, the pair `(p, q)`, its placement and bounds) that is `Copy` and small, with a `Debug` that prints those numbers, and `mesh::memo` keys it by them. The form needs a public reading of the stored constant from `geom` (today `ConicPoly::first` is `pub(super)`).
