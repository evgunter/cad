---
id: a-seated-pin-written-as-an-axis-and-a-number-is-a-finding
kind: issue
title: corpus pins and bolts written as an axis mate plus a numeric slide become findings under the seat ruling; sweep and re-mate them as pivots
status: open
opened: 2026-10-22
priority: P2
cost: M
---


## What

After PR 5555's ruling, the corpus will report a finding for each pin
or bolt that is seated by number. These are written today as an `Axis`
mate plus a numeric `Slide(Z)` (axis plus plane refuses), and its seat
is "flush by number". The ruling makes that a finding, with
`Pivot` as the recourse.

## Owed

Sweep the corpus, the demos and the fixtures for such placements.
Once `flag-and-pivot-pose-kinds` lands, re-mate each one as a pivot.
List them here first, so that stage 4 I's finding counts move with a
stated cause.

## The list (2026-12-25, `msolve/flag-pivot-structural`)

Both kinds are built, and a pivot mate states the axis and the plane across
it, so what is left here is the re-mating. Read off the corpus documents,
`demos/` and `crates/pncad-py/examples`; the test files' own fixtures were
not read one by one.

| Placement | Written | As a pivot |
|---|---|---|
| `tests/corpus/pin_in_bore.rs`, the shouldered pin | the shank wall's axis on the bore's, slid by the housing's height typed apart from it | the shoulder's inner rim on the bore's mouth. This is the case the row is about |
| `tests/corpus/axis_projection.rs`, the bushing on its own copy | one `axis` output read twice, slid by the body's height typed apart | the lower rim on the upper one, or left as it is: the scene is about the axis output read twice |
| `tests/corpus/shaft_and_bearing.rs`, the shaft and the collar | the `axis` outputs, slid by a number | neither: no face of either is seated, the collar standing a half clear of the housing |

The demos and the Python examples write no axis mate beside a slide.

A pivot's seat is proven where the census or an operator decides it. At rest
the census has no lane for a shank in its bore
(`work/atrest/the-census-cannot-record-a-curved-seat-between-two-solids.md`),
so `pin_in_bore` keeps that report either way.
