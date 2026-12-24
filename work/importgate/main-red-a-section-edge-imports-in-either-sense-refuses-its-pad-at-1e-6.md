---
id: main-red-a-section-edge-imports-in-either-sense-refuses-its-pad-at-1e-6
kind: issue
title: Main red at 1e-6: a_section_edge_imports_in_either_sense holds the volume's pad to 1e-6 relative, and the pad follows ε
status: open
opened: 2026-12-24
priority: P2
cost: E
---

Found by `importgate/curved-rings` (PR 10265), and red on main's own tree at
`3310c470c41` with the same numbers.

`a_section_edge_printed_against_its_build_is_carried_on_it_run_back::a_section_edge_imports_in_either_sense`
(`crates/step-import/tests/`) fails at `CAD_TOLERANCE_EPS=1e-6`: "outside the
drum, the arc printed along the azimuth: volume 11.82600524646786 mm³ against
11.82600838732815, pad 0.002165490362525456 mm³". The volume is within its pad
of the closed form. What fails is `imported`'s other clause, `pad <= 1e-6 *
want`: the edge is marched and fitted within ε, so its pad follows ε, and at
1e-6 it is 1.8e-4 of the volume. It passes at 1e-9 and 1e-12.

## Done when

The row passes at all three ε, its bound on the pad following the run's ε.
