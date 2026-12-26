---
id: main-red-the-section-edge-wedges-volume-pad-misses-its-bar-at-1e-6
kind: issue
title: Main red at ε 1e-6: a_section_edge_imports_in_either_sense asks a volume pad of 1e-6 of the volume, and reads 1.8e-4
status: closed
opened: 2026-12-24
closed: 2026-12-26
priority: P2
---

Found by `exch/printed-on-built` running the `step-import` suite at each ε
row, 2026-12-24. Main at `0ac14118f` fails it with the same digits.

`CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p step-import -E
'test(a_section_edge_imports_in_either_sense)'` panics in `imported`
(`crates/step-import/tests/a_section_edge_printed_against_its_build_is_carried_on_it_run_back.rs:208`):

    outside the drum, the arc printed along the azimuth: volume
    11.82600524646786 mm³ against 11.82600838732815, pad
    0.002165490362525456 mm³

The volume is within its stated pad of the closed form. What fails is
`pad <= 1e-6 * want`: the pad is 1.8e-4 of the volume, on a wedge about
2 mm across, where the run's ε is itself 1e-6 m. The test passes at 1e-9
and at 1e-12.

**What would close it:** the test's bar on the pad stated against the run's
ε, or, if a pad that wide is not what the wedge should read at 1e-6, the
term that makes it so.

## Closed

The first of the two ways named above is on main. `imported` in the test file
no longer asks `pad <= 1e-6 * want`: its bar is `PAD_AREA * eps * 1e3` with
`PAD_AREA = 4.0` mm², so it follows the run's ε. At 1e-6 that is 4e-3 mm³,
and the pad recorded above is 2.17e-3 mm³. `PAD_AREA`'s doc says it reads 0.5 to
2.2 of these at ε 1e-6, 1e-9 and 1.37e-12. Read on 2026-12-26, not run.
