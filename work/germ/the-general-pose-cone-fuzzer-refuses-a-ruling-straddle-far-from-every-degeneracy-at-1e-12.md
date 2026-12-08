---
id: the-general-pose-cone-fuzzer-refuses-a-ruling-straddle-far-from-every-degeneracy-at-1e-12
kind: issue
title: section_cert's general-pose cone fuzzer refuses ruling_discriminant_straddle 0.48 m off every degeneracy at 1e-12, on seed 0x2f2f352d9c50d36d
status: open
opened: 2026-12-07
priority: P2
cost: M
---


Found by lane `heldrecords/crossings-one-key` (PR 8734) on its base
measurement: hosted probe run 47897956456
(`heldrecords/crossings-one-key-base-te-1e-12`, main `8eb91f270`,
`CAD_TOLERANCE_EPS=1e-12`). The head run, on a different seed, passed. PR
8734 touches no section code.

## What

`boolean::section_cert::cone_pair_search::the_general_pose_cone_rows_agree_with_the_traced_section`
(`crates/topo/src/boolean/section_cert/cone_pair_search.rs`) reported one
mismatch:

> cone near an apex: cone apex (342.15, 324.16, −210.33), axis
> (−0.5635, 0.2059, −0.8000), α 0.0596, scale 502.88; cone near the apex
> (−22.91, 419.34, −739.01), a (0.8109, −0.3327, −0.4814), α 0.0828,
> margin 0.4813: 4.813e-1 m off every degeneracy (3.4e0 of the
> must-answer floor), refused `ruling_discriminant_straddle`

Reproduce with `CAD_FUZZ_SEED=0x2f2f352d9c50d36d CAD_FUZZ_EFFORT=1` at
`CAD_TOLERANCE_EPS=1e-12`. The pose sits 3.4 times the must-answer floor
from every degeneracy, and the section refuses there instead of answering.
Pin it as a deterministic row beside the fix (discipline §8).
