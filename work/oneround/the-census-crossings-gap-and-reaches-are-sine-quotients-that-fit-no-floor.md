---
id: the-census-crossings-gap-and-reaches-are-sine-quotients-that-fit-no-floor
kind: issue
title: The census's crossing gap and reaches are quotients by the lines' sine read past its levered pose: their rounding, about u·|e|/s, fits no admission floor, so they stay charged until read at Interval or re-posed
status: open
opened: 2026-12-18
---

priority: P2
cost: M

Found by the span-projection unit (U9 of the re-posing census), whose
brief carried these two sites from U5
(`a-vanishing-sine-is-posed-at-the-band-before-any-division`: "they go
with the span-projection unit").

## What

`crates/topo/src/census.rs` `ee_lines_closest` (line 5701) reads where
two edge lines come closest once `parallel_reading` (line 5495) has
decided their sine `s = |da × db|` past the band, levered at the
shorter span (`pm_census_ee_parallel`). The lines' gap,
`gap_from_ends` (line 5772), is `|e·n|/s`, and each reach,
`reach_from_end` (line 5788), is `e·w` with `w = d_y × n/|n|²`. Each is
charged `geom_core::rounding_charge` over `s`: hand-written rounding
machinery, which Ev's ruling on PR 8299 retires.

Neither fits a floor. `n` is `u` off in any direction whatever `s` is,
so the gap is off by about `u·|e|/s` and a reach by about
`u·(|e| + gap/s)/s`. Past a levered pose `s·L > Kε` that is up to
`u·|e|·L/(Kε)`: about `2·10⁻⁵` m for a one-metre pair at ε = 1e-12,
against main's floor `16·u·box` ≈ 1.8e-12 m and PR 9580's `32·u·D`. No
re-posing of the formula alone helps: near parallel, the place two
lines come closest moves by about `δθ·|e|/s` when a direction tilts by
`δθ`, so the quantity is that ill-conditioned in the stored directions.

## Owed

The span-projection brief's rule for a chain that fits neither floor is
that it keeps its site at `Interval`, never a pad. The census is
generic in `T: Real` here, and reading this chain at `Interval` from
`f64` inputs needs a lift such as `Interval::from_certified`, whose
`T: CertifiedBounds` bound would spread to every caller
(`crossing_reading`, the ray's `line_passes`) and every instantiation
of the census. A sine-free pose of what the readers actually decide
(whether the closest approach falls inside both spans, and the gap
there) may avoid the quotient altogether. Either is a design choice
past U9, so both sites keep their charge until this row is taken.
