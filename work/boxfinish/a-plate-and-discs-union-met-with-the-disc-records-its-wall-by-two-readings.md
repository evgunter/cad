---
id: a-plate-and-discs-union-met-with-the-disc-records-its-wall-by-two-readings
kind: issue
title: A disc met with its union with a plate records its round wall by one reading at a member and by another over a box
status: open
opened: 2026-12-27
priority: P2
cost: E
---

**The document**: a plate over `[0, 1 + t] × [0, 1]` and a disc of radius 0.25 about `(0, 0.5)`, both over `z` 0 to 1,
the disc of two arcs that meet level with its centre; `x` is their union. `t` runs over ±1e-4 as `Sym<Interval>`, with
the shipped rules, 4,096 terms and degree 128. The plate's far side moves, and the disc does not.

**What parts.** `disc − x` and `x ∪ disc` answer the same over the box and at `t` = −1e-4, −0.3e-4, 0 and 1e-4, with
nothing left open, and their records differ:

| | verdicts over the box | first difference |
|---|---|---|
| `disc − x` | 9,047 | 9,021 |
| `x ∪ disc` | 11,872 | 9,467 |

There the member records `CurvedPartnerRead::Hull` and `::Coincident`
(`crates/geom-brep/src/pair_section/spline_implicit/curved.rs`) before the `CcDecision` reads of the same cylinder pair,
and the box records the `CcDecision` reads alone. The other eight operations of `x`, and of the plate less the disc, with
the plate or the disc, record whole.

**On main as well** at c58d6dc707, with the same counts and at the same two places. The caller that asks the first
reading was not traced.

**Done when** the two operations take one record.
