---
id: a-crease-whose-face-leaves-its-tied-side-off-square-to-the-ray-is-read-by-no-bound
kind: issue
title: A crease whose face leaves its tied side off square to the ray (|f·r̂| past the band) is refused: the same-side slice argument has no bound for the drift and the slice offset
status: open
opened: 2026-12-06
priority: P3
cost: M
---


## Finding

PR 8191 narrows the tie reading's same-side case (`opening`,
`crates/topo/src/injective.rs:1847`; the argument at `tied_parted`,
`:1798`). It reads only where each face leaves its tied side square to
the ray to the band: `|f·r̂|/|f|` over the rectangle (`TiedSide::off`,
set in `tied_read`, `:2028`), levered at the tie's arm and decided
zero. Past that, the slice argument fails in two places (PR 8191's
review A, MAJOR-1):

- **Drift.** A face's slice tangent is `f` projected along its tied
  side's own tangent `γ′`, not square to the ray. They differ by about
  `(f·r)·bend·s`.
- **Slice offset.** A face's line out of its tied point at `σ` reaches
  the slice `s = σ + ∫f·r̂`, so the two faces' tied points are compared
  at different `σ`.

A demonstrated crossing that every other premise admits is
`crease_rows::an_oblique_crease_that_crosses_is_not_read_apart`.

**Reach (likely)**: creases on cone generators, on oblique cylinders,
and on charts skewed along the ray, wherever the lean excess is under
`|f·r|·Δbend·s` over the cell. Nothing measured reaches it. The census
door and the 16 bore-rim pairs asked alone have `|f·r̂|/|f| ≤ 2e-14`.

## What a fix needs

Two things, and the second is the costly one:

- Read each face's lean on its true slice tangent `N×r`, enclosed over
  the rectangle.
- Show that every face point is reached from a tied point in its own
  slice by a path inside the patch. Over a parameter rectangle nothing
  gives that path where `f·r ≠ 0`: it is a reachability statement, not
  an enclosure. Alternatively, separate the faces in `(s, depth)` with
  `∂_s` enclosed too.

Build it only once a measured ask needs it.
