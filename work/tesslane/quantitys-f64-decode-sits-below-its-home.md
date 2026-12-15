---
id: quantitys-f64-decode-sits-below-its-home
kind: issue
title: quantity decodes f64 bits and scales by powers of two on its own, because the home of both sits in geom-core above it
status: open
opened: 2026-12-15
priority: P4
cost: M
---


Found in the review of PR 9329.

## What

`geom_core::exact` is the home of an `f64`'s decode (`decompose`, `exponent`, `Dyadic::of`), and `geom_core::pow2` is the home of an exact power of two. `quantity` keeps both for itself, shipped:

- `crates/quantity/src/units.rs` `over` decodes the bits of `|canonical|` into a mantissa and exponent;
- `crates/quantity/src/exact.rs` `ldexp` builds `m · 2^p` from exponent bits.

Each says so in a comment: `quantity` is a leaf below `geom-core` (geom-core depends on it for its notation), so it cannot read the home. The comment reconciles two spellings of one decode, and nothing schedules them becoming one.

## The question

Where does an `f64`'s decode belong, so that a leaf crate can read it? Some options:

- a crate below both (the decode and `pow2` alone, no big integers);
- `quantity` itself as the home, with geom-core re-exporting it;
- or a stated reason the two are different things.

The answer decides whether `geom_core::exact::decompose` moves down, and with it `pow2`.
