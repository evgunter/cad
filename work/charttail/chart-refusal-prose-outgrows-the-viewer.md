---
id: chart-refusal-prose-outgrows-the-viewer
kind: issue
title: topo: ChartRegionError's text needs one rewrite: arms too long for the viewer, a hand-spelled defect ending, an unvalued tighter ε, a chart named by string, a torn loop dropped
status: open
opened: 2026-09-22
refs: [error-and-check-text-overflows-its-region]
priority: P4
cost: M
---


## What

Refusal `Display` arms on this program's ground that the viewer shows
and that run past 50 words (literal words, before payload):

| words | site | arm |
|---|---|---|
| 72 | `topo/src/chart_region.rs` `ChartRegionError::CarrierTilt` | |
| 70 | `ChartRegionError::NonPlanarTrim` | |
| 59 | `ChartRegionError::ChartDivergence` | |
| 53 | `ChartRegionError::PeriodFold` | |
| 51 | `ChartRegionError::RayExhausted` | |
| 51 | `ChartRegionError::ArmUnbounded` | |

## The standard

The standard these arms are held to is stated once, in
`work/chrome/error-and-check-text-overflows-its-region.md` (section
"The standard a refusal is rewritten to"), with its word budget and the
test that enforces it.

## How the census was taken, and what it could not see

A static pass over every `impl Display for` block in `crates/*/src`,
split into match arms, counting the words of each arm's string
literals (a `{…}` placeholder counts as one word; a named recourse
constant such as `COINCIDENCE_RECOURSE` is NOT expanded, so a
constant-carrying arm is longer on screen than its count). A realistic
payload adds to every count: a nested refusal (`{e}`, `{source}`)
renders its own arm inside this one. Arms at or above 50 literal words
are listed. The pass does not prove each arm is reachable from the
viewer — most reach it through `NodeErrorKind`'s forwarding arms
(feature tree fault line, status line) or through the checks window —
and a `Display` written outside `impl Display` (a helper returning a
`String`) is not seen.

## The at-rest route no longer renders these whole (2026-09-24, ATREST-8, PR 3185)

A `topo::ValidationError` that carries a `ChartRegionError` (through `CensusUnsupportedCause::ChartRegion`) used to render it whole
behind the at-rest and product badges, composed counts up to 99
words (the ATREST-8 review's measurement). It now classifies each
variant to a short reason and one recourse in the viewer's terms
(`crates/topo/src/validate.rs`, `classify_*`), so that route is
measured by `editor-core/tests/refusal_concision_at_rest.rs` and no
longer by this row. This row's subject is unchanged: the sentence
itself, as the callers that hold a `ChartRegionError` (through `CensusUnsupportedCause::ChartRegion`) directly still read it.

## The unit (2026-12-24)

`RayExhausted` is off the table above: it writes `ray_walk::NoRaySettled`.
The other five long arms stand in `crates/topo/src/chart_region.rs`. The
four sections below are the same enum, so one lane does them together.
The band stays P4 throughout: each is refusal text. The dropped loop was
P3, but its two faces already reach the reader, so what it lacks is a
word.

## Merged from `chart-region-corrupt-spells-its-kernel-defect-ending-by-hand`

`Corrupt` ends "Rebuild the body through the Euler operators, and report
this…" by hand. End it in `geom_core::KERNEL_OR_FILE_DEFECT_ENDING`, as
`NoOutline` does.

## Merged from `chart-region-ray-exhausted-says-read-at-a-tighter-eps`

`TouchingBoundary` ends "or read the pair at a tighter ε", with no value.
`[tolerance.recourse]` offers a tighter tolerance only with the value that
the margin gives, and this arm carries no margin. End it in its lever.

## Merged from `chart-region-arm-unbounded-names-its-chart-by-string`

`ArmUnbounded { chart: &'static str }` is built from literals at each
raising site. Carry `geom::SurfaceKind` and render its name.

## Merged from `chart-region-face-area-drops-the-torn-loop`

`face_area` maps `AreaMiss::Torn(loop)` to the keyless `Corrupt`. Give
`Corrupt` the loop where its source names one.
