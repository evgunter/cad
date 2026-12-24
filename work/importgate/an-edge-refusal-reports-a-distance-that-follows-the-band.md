---
id: an-edge-refusal-reports-a-distance-that-follows-the-band
kind: issue
title: step-import: an edge refuses as in band at every ε_in it is told to try, because the distance it reports follows the band
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found by a sweep of 101 third-party STEP files (2026-12-23, PR 9928's importer, ε 1e-9, optimised build): 47 imported and 54 refused.

- `partcad/partcad` @ `803b9f7166f8`, `examples/feature_import/AeroAssembly_assy_example/AeroFrame_Cap.step` (Open CASCADE 7.7; Apache-2.0; sha256 `316c48440d43`)

Edge `#923` refuses `Reading::EdgeOnDescription` at 1.9999993598578125e-7 m
for a declared ε_in of 2e-8 m, and just under ten times ε_in again at
1e-9, 1e-8, 1e-7 and 1e-5. Ten times is the top of the band, so the number
is probably the band's own edge and not a gap that was measured, and
"import with a larger ε_in" never helps. The cause was not traced in the
code. Open CASCADE reads the file as one solid of 101 faces.

The advice does work where the gap is real: NIST's `motor_flange.stp`
(3.8e-9 m) imports at that ε_in with Open CASCADE's volume.

A native witness (CANAL's survey, 2026-12-24, main `ad6bf5f51a6`, ε 1e-9):
two crossing rods, radii 10 and 6 mm, united, written to STEP and read
back. It refuses `Interpretation{Ambiguous{EdgeOnDescription, gap
9.99999e-9, k 10, eps 1e-9}}`, the gap again at the top of the band. So a
plain pipe tee does not survive its own round trip. The probe is on
`canal/survey-probes`. Whether it has this row's cause was not checked.
(CANAL orchestrator)
