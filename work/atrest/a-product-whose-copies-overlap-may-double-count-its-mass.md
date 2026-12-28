---
id: a-product-whose-copies-overlap-may-double-count-its-mass
kind: issue
title: The mass of a product whose copies overlap counts the overlap twice, and the measurement says nothing
status: open
opened: 2026-10-21
priority: P1
cost: M
design: true
---


Raised by a designer on the one-body-or-two fork (PR 5494, 2026-10-21); unverified. `mass_properties` sums over solids, so a product whose copies overlap (the corpus heat sink's fins sunk into its base) counts the overlap twice, while a union would not. Check whether `Measure` volume over such a product refuses or reports silently with only an interference finding beside it. If it is silent, that is a live wrong answer.

## Confirmed (2026-12-24)

Run at `f64` on main at `0e0479ae5fc`: `product_recorded`, then
`topo::mass_properties` on its `body`. Every answer came back with a pad
of 0 and `stop: Met`, as an exact one does.

| Product | Volume reported | Volume of the material | Findings on `Product::census` |
|---|---:|---:|---:|
| the heat sink's base and 5 fins, each sunk 1/16 into it (`corpus::heatsink::placed_fins(5)`) | 1.3212890625 | 1.27734375 | 25 |
| two unit cubes, one moved by 0.25 (`twin_pair` in `docm5_subject.rs`) | 2.0 | 1.25 | 1 |
| two unit cubes in one place | 2.0 | 1.0 | 1 |

**Why.** A `⊔`'s gate refuses nothing that the census finds
(`AtRestPolicy::finish_assembled`, `crates/topo/src/props.rs`), so the
product is a finished body, and `mass_properties` measures any finished
body as the sum over its solids. Its docs do not say so.

**Who is told.** Only a caller who reads `Product::census` or runs the
at-rest check. `editor_core::product`, and `product` in Python, return the
body alone (read in the code, and not run from Python).
`docs/guide/assembly.md` measures an assembly by exactly
`product(stand, ev).mass_properties(..)`.

**To decide.** The overlap itself stays a finding and no refusal
(`crates/topo/README.md`, C6). What is open is what a measurement of such
a body answers: a typed refusal, or the sum with the overlap said beside
it. The surface area has the same question, and an assertion that quiets
an overlap leaves the sum as wrong as before.
