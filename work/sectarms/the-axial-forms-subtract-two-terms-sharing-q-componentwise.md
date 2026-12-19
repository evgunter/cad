---
id: the-axial-forms-subtract-two-terms-sharing-q-componentwise
kind: issue
title: the cylinder's and cone's box readings form w = q − â(q·â) and J·q componentwise, two terms sharing q, so they read up to twice their range; a matrix-first (I − ââᵀ)q reads it exactly
status: open
opened: 2026-12-15
priority: P2
cost: E
---


Found by PR 9325's review (site 7 of
`sectarms/enclosures-read-a-weaker-bound-where-a-stronger-one-exists`).

## What happens

Two box readings about an axis `â` compute a vector componentwise as
`v − â·(s·(v·â))`, so each component subtracts two terms that share `v`.
In interval arithmetic the two are read as independent operands, and
the component reads wider than its range:

- `axial_split` (`crates/geom-brep/src/ssi/enclose.rs:445`) forms the
  radial vector `w = q − â(q·â)` of `q = p − origin`.
- `Hessian::Axial::apply` (`enclose.rs:921-934`) forms the cylinder's
  gradient `J·q = (q − â·k(q·â))/r`.

Forming the matrix `(I − ââᵀ)` (and `(I − k·ââᵀ)`) from the axis first
and applying it to the box reads the sampled range exactly, by the
reviewer's measurement, as width per unit box width:

| pose | today | matrix-first, and the sampled range |
|---|---|---|
| cylinder gradient, `z` axis | `1, 1, 2` | `1, 1, 0` |
| cylinder gradient, axis `(1, 2, 3)` | `1.43, 1.86, 2.29` | `1.29, 1.29, 1.00` |
| cone gradient `∂z`, `α 0.5`, on `x` at `z 1` | 3.2 | 0 |

The cone's `∂x` (3.2 against 0.001) does not move with it: that part
needs a Hessian enclosure.

## Readers

- `implicit_gradient_enclosure` (`enclose.rs:535`), the Krawczyk
  operator's Jacobian and limb 3's `graph_margin`;
- `OnePoint` (`enclose.rs:941`);
- `Radial::gradient` (`enclose.rs:506`), the cylinder's mean-value form.

`Quartic::gradient` (`enclose.rs:793`) reads the same `w`
(`radial * w[i] + axis[i] * along`), and `ConeParts` (`enclose.rs:584`)
is built on `axial_split`; both need the same check.

## Next

Form the projector from the axis and apply it to the box in
`axial_split` and `Hessian::Axial::apply`. Pin the three widths above.
