---
id: a-fate-cuts-chord-divides-nothing-where-a-lump-stands-inside-two-flush-ones
kind: issue
title: A fate cut's chord divides nothing where one lump stands inside two that are flush along the line, so lump ∩ slab refuses and slab ∩ lump builds
status: open
opened: 2026-12-26
priority: P2
cost: M
---

**Found** by the unit `a-fate-cut-touch-end-on-an-edge-of-its-faces-division-is-unplaced`. Before it
the document refused that a fate cut's end lies in no corner.

The slab is `y` in [-1, 5], `z` in [-0.5, 1], `x` in [-1, 5]. Each wedge is a triangle in
`(y, z)` over a range of `x`, and the lump is the wedges united in the order given. `f64`,
default ε, at rest.

| wedge | `(y, z)` | `x` |
|---|---|---|
| 1 | (2, 1), (1.25, 1), (1.5, 0.5) | 0 to 1 |
| 2 | (2, 1), (1.5, 1.5), (1.5, 0.5) | 0.25 to 0.75 |
| 3 | (2, 1), (2.75, 0.5), (2.75, 1.25) | 0 to 1 |

`lump ∩ slab` refuses `ClassificationInvariant`, "a fate cut's outline does not close on the dropped
face, so one of its chords divides nothing" (`Limit::DividesNothing`,
`crates/topo/src/boolean/fate.rs`, raised at the end of `cut`). `slab ∩ lump` builds 0.375 and
`lump ∖ slab` 0.15625.

**How often.** 5 of 24,000 operations of drawn lumps, and 3 of 113,350 on the small grid, which are
the orders of this one document. In the containment fallback the same limit leaves the face uncut and
builds.

**Not traced**: which kept edge of the outline is missing, or is laid on the wrong side.

**Done when** the document builds in both orders.
