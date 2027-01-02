---
id: the-virtual-apex-rows-check-the-pinned-volume-inside-a-band-narrower-than-its-bracket
kind: issue
title: The virtual-apex Boolean rows (sweep a_plane_moved_to_a_cone_apex) check the pinned volume against a 1e-9-relative band its own bracket is wider than, and are not held to that bracket
status: open
opened: 2026-12-27
priority: P3
cost: E
---



Filed by the pair's-own-reach unit's review fix pass (`sectcone/pair-own-reach`, PR 11236), from its open question 2.

## What

The rows of `crates/sweep/tests/a_plane_moved_to_a_cone_apex.rs` that build every op of a frustum or a plate against a box near a virtual apex (`every_op_builds`, and the rows around it) check each body's pinned volume reading against the oracle's sliced volume within a `1e-9`-relative band (`Want::Body(v, 1e-9 * v.max(1.0) + slack)`). The pinned reading's own bracket (`topo::test_support::pinned_volume`'s `volume_pad`, `1024·ε` of mean boundary displacement) is wider than that band at these poses: measured on the countersink row (`a_section_plane_through_a_countersunk_holes_virtual_apex_builds_every_op`, the union at `w = 0.3`, default ε), the bracket is `6.7e-6`, while the pinned reading stood `1.2e-7` under the oracle against a `1.2e-7` band (CI 51827196452), and the volume read at ε (`topo::test_support::volume_at`) stood `1.8e-11` under it. The countersink row now reads the volume at ε, its bracket charged (`assert_volume_near`), and the pinned check is held to the band plus the pinned bracket. The other rows pass inside the narrow band today, but nothing holds them to their bracket: a reading that moves within its bracket can turn them red without a defect, and a band that is narrower than the reading's bracket certifies nothing about the body.

## Done when

Every op row in the file checks its volume as the countersink row does (read at ε with its bracket charged, `volume_at`, `assert_volume_near`), or charges the pinned reading's bracket in its band, and the narrow `1e-9`-relative check is kept only where the reading's bracket is inside it.
