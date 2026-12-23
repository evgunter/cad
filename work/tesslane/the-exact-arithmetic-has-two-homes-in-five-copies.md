---
id: the-exact-arithmetic-has-two-homes-in-five-copies
kind: issue
title: Exact dyadic arithmetic and exact orientation each have several homes: mesh's boundary read ships the first BigInt dyadic, beside four test-only ones and geom-core's Expansion predicates
status: closed
opened: 2026-12-14
priority: P1
cost: M
closed: 2026-12-15
pr: 9329
---


Found by both reviews of PR 9299 (style lanes), and weighed on its fix pass. `python3 scripts/work.py territory --files -` names no other program for `crates/geom-core/src/exact.rs`, so this is filed on the slate of the branch that found it.

## What

`mesh::read_bounds` decides every predicate's sign exactly: an interval enclosure first, and where it holds zero an exact big-integer value (`crates/mesh/src/bounds/arith.rs`, `Dy`, `m · 2^e` over `num_bigint::BigInt`). The tree holds that logic in other places:

- **The exact dyadic.** `geom-brep/src/exact_dyadic.rs` (test-only, `pub(crate)`; near line for line the same type and decode), `geom-core/src/test_support.rs` (~486), `topo/src/props.rs` (~10551, ~10569), `topo/src/props/quad_lane.rs` (~2503), and the private f64→BigInt decoder at `geom-brep/src/ssi/compensated.rs` (~314). Mesh's is the first that ships.
- **Exact orientation.** `mesh::bounds::pred::orient` and `line_side` beside `geom_core::exact::triple_product` and `geom_core::exact::line_side` (the same determinant, filtered by Shewchuk's static bound and decided by `Expansion`).
- **Exact scaling by powers of two.** `mesh::bounds::arith`'s `pow2` and `scaled` (an exact `x · 2^n`, rounded outward only where the result is subnormal and inexact) sit beside `geom_core::pow2` (`geom-core/src/real.rs` ~1352), the `exponent` (through `libm::frexp`) and `geom_core::pow2` scaling `geom-brep/src/polygon_orientation.rs` (~103, ~197) brought in with `of_polygon`, and `quantity/src/exact.rs`'s `ldexp` (~649).
- **The interval filter.** Since the fix pass the read's filter is `interval_transcendentals::DInterval` (the arithmetic under `geom_core::Interval`), so that one is now shared.

## Why each existing home could not serve the read as it stands

- `geom_core::exact::Expansion` is exact only where no product overflows or falls below the normal range (its own precondition, `exact.rs` ~76). The read's predicates reach degree 16 in f32 coordinates (turning order about a line where two planes meet: a degree-4 direction against two degree-6 arms), and a degree-7 product of f32 values can fall into the subnormals. It cannot serve.
- `geom_core::exact::line_side` is one of the read's predicates (degree 3 on four points), on f64 points; the read's `line_side` takes a built rational point. It could serve the ray tests from a corner, not from a built point.
- `geom-brep`'s `exact_dyadic::Dy` could serve as the type, but it is test-only and crate-private there; making it shared is a cross-crate change.

## What closing it takes

One exact dyadic type in `geom-core` (below `geom-brep`, `topo` and `mesh`), with the decode from f64, ring operations, sign, and f64 bounds at every magnitude (the read's `bounds_of` and `ratio_bounds` are that last part); each copy above reads it. And one exact-orientation door that takes its inputs as that type, of which `triple_product`'s Expansion path is the fast case.

## Closed

PR 9329. `geom_core::exact` holds the one exact dyadic (`Dyadic`, with `decompose` as the home of an f64's decode, the ring operations, the sign, exact scaling by a power of two and outward f64 bounds at every magnitude) and the one exact-orientation door (`det3` over `ExactRing`, with the interval and the dyadic as its instances, and `line_side` as the f64 entry with the expansion as its middle tier). Mesh's boundary read, geom-brep's and topo's test dyadics, the compensated decoder, `polygon_orientation`'s exponent, step-import's `in_range` and mesh's `cert::binade` read it; their own copies are gone.

What it did not close, each on a row of its own:

- `triple_product` keeps a six-term body beside `det3`'s, because readers of its components exist: `triple-product-keeps-a-second-form-of-det3`.
- Test-only decode helpers still read their own bits: `test-only-f64-decodes-read-their-own-bits`.
- `quantity`'s decode and `ldexp` sit below the home: `quantitys-f64-decode-sits-below-its-home`.
- `Dyadic::bounds` is wider than one step below the normal range: `dyadic-bounds-are-wider-than-one-step-below-the-normal-range`.
- A truncation of an f64 to k significant bits, written twice (found by the review, not this item's class): `truncating-an-f64-to-k-significant-bits-is-written-twice`.
