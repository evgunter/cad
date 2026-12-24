---
id: main-red-a-section-edges-volume-pad-is-over-its-bar-at-1e-6
kind: issue
title: Main red at 1e-6: a_section_edge_imports_in_either_sense reads a volume whose pad is over the test's bar
status: closed
opened: 2026-12-24
priority: P2
cost: E
closed: 2026-12-24
branch: importgate/section-pad-bar
---

Found by IMPORTGATE's lane on PR 10467, whose branch met it after a merge
of main. Main alone fails it too, at `5a14261dc`, with the same numbers.

`step-import::all`
`a_section_edge_printed_against_its_build_is_carried_on_it_run_back::a_section_edge_imports_in_either_sense`,
at `CAD_TOLERANCE_EPS=1e-6`, debug build:

```
outside the drum, the arc printed along the azimuth: volume 11.82600524646786 mm³ against 11.82600838732815, pad 0.002165490362525456 mm³
```

The body imports, and its volume agrees with the closed form within its
pad. The pad is what fails: the test asks for at most 1e-6 of the volume
(1.2e-5 mm³), and it is 180 times that. It passes at 1e-9 and 1e-12.

Not looked into: which merge moved it, or whether the bar was ever met at
1e-6. If the pad follows ε by design, the bar should follow it too; if it
grew, the cause is in the volume's reading.

IMPORTGATE's `curved-rings` met it too, on main at `3310c470c41` with the
same numbers. The edge is marched and fitted within ε there, which is a
reason for its pad to follow ε. The clause that fails is `imported`'s
`pad <= 1e-6 * want`.

## Done when

The row passes at all three ε.

## Closed (2026-12-24)

The pad follows ε by design, and the test's bar follows it now:
`work/importgate/a-section-edge-imports-row-is-red-at-1e-6-on-its-volume-pad.md`
has the numbers.
