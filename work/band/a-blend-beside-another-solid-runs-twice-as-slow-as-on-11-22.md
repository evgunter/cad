---
id: a-blend-beside-another-solid-runs-twice-as-slow-as-on-11-22
kind: issue
title: blend_per_shell_carry's island-beside-a-blend row runs 2.3x slower than on 11-22 and left the fast set
status: open
opened: 2026-12-10
priority: P3
cost: M
refs: [fast-set-drift-12-10-the-outliers-moved-to-the-slow-set]
---

## Finding

`sweep::all blend_per_shell_carry::a_blend_beside_another_solid_builds_when_it_clears_it`
(`crates/sweep/tests/blend_per_shell_carry.rs:329`) builds two bodies
with booleans, each an island box inside a cavity. It fillets their 12
outer edges, then a void and its island's 24 edges in one request, and
checks tier 3 and the closed-form volumes. The drift check's run
48491900934 (main `47fbdfc8`, 2026-12-10) read it at 0.508 s alone on
the median runner. Its PR-run median was 0.725 s over 163 runs
(0.507-6.049 s). On 11-22 its PR-run median was 0.320 s, so it is now
2.27x that, the largest growth of the 58 moved rows that have an
11-22 reading. Its siblings `a_carried_shell_is_byte_identical_down_to_its_pcurves`
(0.297 s alone) and `a_shell_carved_in_place_matches_it_carved_alone_then_unioned`
(0.254 s) moved too, and neither was over 0.3 s p90 on 11-22. The file
has had no content edit since 11-22 (`a1f92bc442`, a records fix
pass). `crates/sweep/src/blend/*` took 42 merges in the window,
from STRUT, GERM, SCALAR, BIND, VERDICT and VGEOM among others, and
no single one stands out by reading. The cause is unsure.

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
