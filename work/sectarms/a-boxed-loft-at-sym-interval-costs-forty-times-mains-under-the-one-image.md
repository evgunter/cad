---
id: a-boxed-loft-at-sym-interval-costs-forty-times-mains-under-the-one-image
kind: issue
title: A boxed loft at Sym<Interval> costs over a hundred times main's under the one image function
status: open
opened: 2026-12-14
---


`editor-core::all eval10_section_reads_the_nominal::a_box_over_a_section_width_lofts_the_family_it_spans`
(`crates/editor-core/tests/eval10_section_reads_the_nominal.rs:241`)
lofts a square section whose width is a ±1 cm box, at `Sym<Interval>`.
Without this PR it is a fast-set row: 0.27 s in another PR's
`closure.yml` run on 2026-12-14 (run 49262186595). On PR 7537's heads since it merged
main at `56fc46e64b` it costs 34–46 s alone on the hosted runner
(`closure.yml` runs 49241779693, 49257681332, 49264525360), so it is
red there against the fast-set bar. PR 7537 moved it to the slow set
in `.config/nextest.toml` and did not trace where the time goes.

The loft's walls are spline charts, so each wall edge's chart image is
now the one image function's (`crates/geom-brep/src/carrier_image.rs`),
read at the loft's scalar, where main's took the degree-1 image at its
fixed schedule. That is the likely place to look, and it is unmeasured.

## Done when

The row's cost on the head is measured against main's, the step that
takes it is named, and the row is either back under the fast-set bar or
kept in the slow set with that reason written beside it.
