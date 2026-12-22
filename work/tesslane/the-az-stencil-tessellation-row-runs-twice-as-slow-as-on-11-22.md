---
id: the-az-stencil-tessellation-row-runs-twice-as-slow-as-on-11-22
kind: issue
title: the A-by-Z stencil tessellation row runs 2.2x slower than on 11-22 and left the fast set
status: open
opened: 2026-12-10
priority: P3
cost: M
refs: [fast-set-drift-12-10-the-outliers-moved-to-the-slow-set]
---

## Finding

`mesh::all issue111_az_needle::survives_az_stencil_tessellates_watertight`
(`crates/mesh/tests/issue111_az_needle.rs:208`) intersects the
stencil-A prism with the Z prism, then tessellates the result at δ
0.1, 0.01 and 0.001. It checks that each mesh is watertight and has
the exact volume. Every carrier is a line, so the three δ do the same
work. The drift check's run 48491900934 (main `47fbdfc8`, 2026-12-10)
read it at 0.440 s alone on the median runner. Its PR-run median was
0.749 s over 26 runs, with a narrow range of 0.479-0.961 s, so this is
a steady cost and not a spike. On 11-22 its PR-run median was 0.336 s,
so it is now 2.23x that. The test file is unchanged since 11-15.
`crates/mesh/src` took 36 merges since 11-22, among them 7615
(`9fc42bd473`, 12-05, `tesslane/certificate-decides`), 8613
(`0ca28ecdd8`, 12-07, `tesslane/rectangle-faces`) and 7573
(`48454945ff`, 12-04, `tesslane/join-split`). Whether the cost is in
the tessellation or in the `topo::intersect` before it is not
separated, and which merge added it is unsure.

## Context

GREEN's drift sitting moved these rows to the slow set (PR
`green/fast-set-drift-1210`; the readings and method are in
`work/green/fast-set-drift-12-10-the-outliers-moved-to-the-slow-set.md`). They now run nightly, and per PR only on a PR
that edits their file or spells their names. That keeps the fast gate
fast, but it means a further slowdown here is seen only by the nightly.
The baseline is the 11-22 PR-run medians in
`docs/perf-data/fast-set-times/2026-11-22-gate-p90-over-0.3.tsv`. 58
of the 90 moved rows have one, and their median grew by 1.32x since
then (`geom-core`'s by 0.97-1.00x). Only three grew by more than
1.57x. Nothing was run to produce this row: it is a reading of the
drift check's log and the history.

## What is needed

Time the row alone on a main from before the window and on today's
main (`probe.yml` with a filter on the test, at both refs). If the
gap holds, bisect the merges named above and decide whether the cost
is earned. If it is earned, close this row. If not, fix it and move
the row back to the fast set.
