---
id: the-cone-stores-its-slope
kind: unit
title: Surface::Cone stores its opening as its slope k = tan α, not its half-angle; every reader, STEP import/export and the representability margins move
status: closed
opened: 2026-11-21
closed: 2026-12-25
priority: P1
cost: H
parent: the-cone-has-no-implicit-enclosure-or-metres-conversion
refs: [7326]
branch: coneslope/slope
---


Decided by Ev on `[ev]` PR 7326 (2026-11-22: "sure sounds good"). A cone stores its opening as its slope `k = tan α`, the generator's radial run per unit of axial rise. C9 states it.

**What moves:**
- **Producers:** revolve stores `|dr|/|dz|` directly instead of `atan` of it, and the blend arm and the section certificate's cone search store their own ratios.
- **STEP:** STEP import converts once (`tan`), and export converts once (`atan2`).
- **Readers:** read `cos α = 1/√(1+k²)` and `sin α = k·cos α`, with no transcendental at any scalar.
- **Representability:** becomes `k > 0` and `1/k > 0`.
- **Also moving:** `same_content_by`, the offsets (`v` shifts by `d/k`), and every `half_angle` reader (about 266 files).

**Sequencing:** it starts after the cone units in flight land, so it rebases nobody's work mid-flight: `the-search-certificate-reads-limb-two-through-the-edge-reader`, `the-tube-enclosure-has-a-cone-arm` and `the-cone-ruled-side-on-the-section-value`. Those cross `sin α`/`cos α` at `Interval`; this unit replaces those crossings with the slope's algebra.

Priority: P1, an architecture that entrenches as more cone readers are written.

## Spec (2026-12-24)

**Tier: dual, letter H**: a representation that every cone reader depends on, hard to change later.

What moved since this row was written: the opening is held by a type with one mint, `geom::HalfAngle` (`crates/geom/src/surfaces/half_angle.rs`), whose `sin_cos`, `sin`, `cos` and `tan` nearly every reader uses. So the representation changes behind one type.

- The type holds `k`, is named for what it holds, and so is `Surface::Cone`'s field. Its mint keeps the present discipline: four exact reads and no band, the same points refused at every scalar.
- `sin α` and `cos α` are read with no transcendental at any scalar. An angle comes in through one named conversion (STEP import, a caller's or a fixture's angle), and goes out through one.
- A producer that knows the ratio states it and never goes through an angle: revolve, the blend arm, the section certificate's cone search, offsets, fits.
- C9 in `crates/geom-brep/README.md` states the ruling (Ev, PR 7326: "sure sounds good"). Its sentence, "a cone stores its opening as its slope `k = tan α`", was lost in the README's rewrite (`a94b23380e8`). It comes back with this unit.
- `a-cone-partners-sine-is-a-root-of-one-less-its-squared-cosine` rides along.
- Rows show what the change buys: a needle cone and a nearly flat one read at `Interval` with no widening from a sine, and a revolved ratio is stored bit for bit.

## Closed

2026-12-25, PR 10890. `geom::ConeSlope` holds `k = tan α`, and
`Surface::Cone`'s field is `slope`. An angle comes in by
`from_half_angle` and goes out by `half_angle`, and every producer that
has the ratio states it. Where this row said "`k > 0` and `1/k > 0`", the
mint ends at `2^52`: every half-angle an `f64` states has a smaller slope,
and every slope below it goes out as an angle that comes back in. The
sine and the cosine are read off the slope in a double-double and rounded
once (`Real::slope_sin_cos`), because a reader multiplies them by a height
as long as the apex is far. C9's sentence is back in
`crates/geom-brep/README.md`.
