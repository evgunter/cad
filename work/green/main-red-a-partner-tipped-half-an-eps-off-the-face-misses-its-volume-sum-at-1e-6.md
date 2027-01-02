---
id: main-red-a-partner-tipped-half-an-eps-off-the-face-misses-its-volume-sum-at-1e-6
kind: issue
title: Main red at 1e-6 (slow set): a partner tipped half an ε off the face misses its volume sum by 1.6e-9, against a fixed allowance of 1e-9
status: open
opened: 2027-01-02
priority: P2
cost: E
---

## Measured (2027-01-02)

`topo::all a_vertex_read_by_two_sector_passes::a_partner_tipped_off_the_face_builds_sound_or_refuses_typed_at_every_pose`
is red at `CAD_TOLERANCE_EPS=1e-6` on main `00023a7daf5`, and with the same
numbers on `f4e1aa9ab2c`, the main before PR 12424:

```
crates/topo/tests/a_vertex_read_by_two_sector_passes.rs:1904
continuing the lying pyramid's face, the pyramid lying 0.5ε off the top, at rest:
|y − x| + |x ∩ y| 6.01140066123199, want 6.011400662873688
```

The bodies themselves are not at fault in the tier 3 check, the sampled
material or the oracle, which the test reads before the sum.

The two sums are 1.6e-9 apart, and the test allows a fixed 1e-9 (`:1903`) at
every ε. The offset that it draws is `0.5ε`, 5e-7 here, and is read as zero,
so a result may stand off the exact one by more here than at the default ε.
So the allowance is the first suspect. Not shown: no pose was worked out by
hand.

## Done when

The difference is accounted for. If it is the offset's, the allowance follows
ε and the area; if not, the volume is wrong and the row is re-banded.
