---
id: a-ridge-in-band-over-a-notchs-corner-refuses-as-a-kernel-fault
kind: issue
title: a bar whose ridge runs in band over a notch in a face refuses as a kernel fault (two crossing germs along one direction, or an odd number of crossing records)
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P2
branch: splitdoor/germ-in-band
pr: 11515
cost: M
---


Found by the second review of PR 10816, and not of its making. A triangular bar
whose ridge starts within half a zero band or so of a plate's top, over a notch
cut into the plate's side, refuses every operation as
`BooleanError::ClassificationInvariant`, which is the kind for a kernel fault,
on input that is only near the band.

| what it says | poses |
|---|---|
| two crossing germs of a vertex pair lie along one direction in one sector entry | 48, 162, 870, 935 |
| odd number of surviving crossing records at a vertex pair | 170 |

The poses are of the review's third family at ε 1e-9: branch
`splice/review2-10816-confirm-rows`,
`analysis/splice/joined-run-battery/review2/rv3_bars.rs`, `RV_FAM=3 RV_SEED=5`,
`RV_ONLY` the pose. Over that family's 1,000 poses main refuses 11 operations
so: `B ∖ A` at all five, and the other three at 48 and 935. The other three
operations at 162, 170 and 870 it refused earlier, as `CurvedPierceUnsupported`,
and with PR 10816, which takes that refusal away, they reach the same fault: 20
in all. The count is the same with no joined run read against the boundary, so
the split does not make them.

What is owed is the fault's own cause, or a refusal in band. It may share one
with
`a-prism-starting-in-band-of-a-face-beside-its-side-breaks-a-germ-invariant`.

## Closed (2026-12-26)

None of the five poses ends as a fault. They build, by every operation, at the volumes that clipping gives, but for the bar less the plate at 170: that body is built, and the finish refuses it, since it reads in band whether the body crosses itself at the corner (`work/censusread/a-ridge-in-band-over-a-corner-leaves-a-union-whose-touch-of-itself-the-gate-reads-in-band.md`) (`topo`'s `planar_lane_rows::a_ridge_rising_off_a_face_beside_a_notchs_corner_builds` pins one pose of each kind, at the three ε).

The trace: at a corner of the notch the ridge stands on the plate's top within the band, and rises off it along its own length. Its two faces cross the top along two rays that part by less than the band at the corner's shorter edge, a piece of the notch's rim some 100 ε long. Two readers took the two for one:

- `insert::cut_order` had only their directions to order them by, at that short edge (48, 162, 870, 935). It now reads them by the ridge between them: which side of the top it is on, read at its own length, and which way its faces turn about it (`insert::edge_order`).
- `recl`'s bisector graze resolved one crossing for a bisector, and dropped the other's record (170). It now resolves one for each face that the bisector lies on.

Two crossings that nothing orders refuse as the coincidence they are, and no longer as a fault.
