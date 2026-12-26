---
id: main-red-a-section-edge-in-either-sense-misses-its-volume-pad-at-1e-6
kind: issue
title: main red at 1e-6: an imported section edge's wedge has a volume pad wider than its row allows
status: open
opened: 2026-12-24
priority: P1
cost: E
---

`a_section_edge_imports_in_either_sense`
(`crates/step-import/tests/a_section_edge_printed_against_its_build_is_carried_on_it_run_back.rs:220`,
slow set) is red at `CAD_TOLERANCE_EPS=1e-6` on main `0e1abbc94e`, and the
same on the admission-floor branch (PR 9580). It passes at 1e-9 and at
1.37e-12. Its assertion at line 208 asks `pad <= 1e-6 * want`; for "outside
the drum, the arc printed along the azimuth" it reads

    volume 11.82600524646786 mm³ against 11.82600838732815, pad 0.002165490362525456 mm³

The volume is within its pad. The pad, 1.8e-4 of the volume, is 180 times
what the row allows at every ε, though the reading is asked for at a length
that scales with ε (`topo::test_support::pinned_resolution`).

## What would close it

The row's bound on the pad read off the run's ε, as the reading's target is,
or a reading at 1e-6 that meets `1e-6` of the volume.

## 2026-12-26: still red, held by IMPORTGATE's open PR (GREEN, lane C)

Main `a3c1da3fa4f` reads the same at ε 1e-6 (pad `0.002165490362909543` mm³), run locally.
IMPORTGATE's PR 10793 (`importgate/section-pad-bar`, test and rows only) sets the bar to 4 mm² of
ε and closes this row. It is open and unmerged, last pushed on 12-24 at `7c789993a7a`. Its one red
check is lint, which stopped on `geom-core`'s doc link to `scalar::NumberOf`, main's on that day.
It needs main merged in and its checks run again. Left to that PR.
