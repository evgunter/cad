---
id: a-spindle-sheet-exports-as-degenerate-toroidal-surface
kind: issue
title: step-export: a Surface::Spindle face refuses UnsupportedSurface; AP214's twin is DEGENERATE_TOROIDAL_SURFACE (|R| < r) or TOROIDAL_SURFACE (horn)
status: open
opened: 2026-11-03
priority: P3
cost: M
---

(SPIRICARM, stage 1 of `horn-and-spindle-tori-have-no-representation`, the consumer rows its ruling names.)

## What

`step-export`'s surface printer (`crates/step-export/src/writer.rs`) refuses a `Surface::Spindle` face with `StepExportError::UnsupportedSurface`. Its AP214 twin is `DEGENERATE_TOROIDAL_SURFACE(|R|, r, select_outer = R > 0)` for `|R| < r` and `TOROIDAL_SURFACE(r, r)` for the horn, the placement the kernel frame as for `Surface::Torus` (the designers' mapping, PR 6464 body; its `v` convention needs checking against ISO 10303-42).

## Done when

A spindle face exports and round-trips through the import (`degenerate-toroidal-surface-imports-as-a-spindle-sheet`, on `exch`'s slate).

## Met by our own bodies (2026-12-26)

The STEP round-trip survey met this more than any other cause: at ε 1e-9, 77 of
its bodies do not leave the kernel for it (38 full revolves, 34 part revolves,
3 pairs and 2 filleted caps). The smallest is a **pointed dome**: the half
profile (0, 0), (10 mm, 0), an arc to (0, 30 mm), turned once. Any arc that a
revolve turns about an axis nearer to its centre than its radius makes one: a
bullet, a lens, a domed cap. **I propose P0**: it is a
normal verb on normal geometry. The header keeps the band that EXPORT gave it.
