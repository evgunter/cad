---
id: main-red-an-arc-held-row-of-pr-7543-costs-over-a-second-in-the-fast-set
kind: issue
title: Main red (the gate's fast-set time check): geom-brep's two_arc_held_ellipses_through_one_point_meet costs 1.1 to 1.3 s against the 1.0 s bar
status: open
opened: 2026-12-01
priority: P0
cost: E
---


Filed by the ONEROUND orchestrator on 2026-12-01; the test is ONEROUND's own.

The hosted `test (kernel)` job's fast-set time check fails on `geom-brep curve_pair::arc_held_rows::two_arc_held_ellipses_through_one_point_meet`: 1.082 s alone (1.082, 1.083, 1.083; job 142581564625, on PR 7634's branch at `4ec27115b3`) and 1.329 s (job 142581307122, on PR 7985), against the 1.0 s bar. The test came with PR 7543 (`conic-pair-readers`, merged `a956fd3f7e` at 07:02Z; the test's commit is `3e8f3a8007`). No hosted kernel job concluded on that PR before it merged (each run was cancelled by the next push, the last by the row's own commit), so the gate never timed it; a lane's box does not show it. It fails the kernel job of every PR that runs geom-brep's fast set.

**With** a fresh lane (`oneround/arc-held-row-over-the-bar`, a PR against main): time PR 7543's test files alone, move this test and any other of that PR's at 0.25 s or more into the `ci` profile's slow set (implementer-discipline §2), with the hosted kernel job on its PR as the check.
