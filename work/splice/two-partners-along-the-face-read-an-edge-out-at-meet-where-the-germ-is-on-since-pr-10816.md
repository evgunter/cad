---
id: two-partners-along-the-face-read-an-edge-out-at-meet-where-the-germ-is-on-since-pr-10816
kind: issue
title: Since PR 10816, two partners-along-the-face scenes build with A's edge at MEET read Out where the germ has it On, at every eps
status: open
opened: 2026-12-26
priority: P2
---


Filed by GREEN's lane A (round 10), from GREEN's P0
`main-red-partners-along-the-face-reads-an-edge-out-where-its-germ-is-on`.

## Measured

`topo`'s slow row
`a_vertex_read_again_classes_every_edge::partners_along_the_face_build_sound_against_the_germ`
(`crates/topo/tests/a_vertex_read_again_classes_every_edge.rs`, about 85 s)
fails at every ε (default, 1e-6 and least) in two scenes alike, `lifted φ 250 k -100` at scale
0.03 and at scale 1, under the ray, turned, in `y − x`:

> A's edge EdgeKey(13v5) at MEET reads [Out], the germ On

The germ check (`check` in the test file) reads the reduction's vertex rows:
one row was found at `MEET`, with the wrong class, none missing or doubled.
The whole `probe.bad` list holds only these two germ rows, so the material
check of the same cells (`probe_material`: the ops, tier 3, points beside
`MEET`) found no wrong solid there. **The build may still be wrong**: the
cell's row at `MEET` disagrees with the germ, and that row is what the
reduction reads to build, so a body steered by it may differ from the right
one where the probe does not look. If SPLICE finds it does, this row ranks
up. The tally on main `e5036646f6d`: cells 3024, built 2084, empty 372,
refused `Escalated` 480, `CoincidentWedges::Overlap` 40, `PartnerAlongFace` 48,
`partner: Escalated` 4.

**Bisected** at the default ε, locally on main's first parents from the 12-25 nightly
`977a256b551`, where the row passed (57 s on the hosted runner): green at
`1184617e4c2` (#11160), red at `46556a5b3c1`, SPLICE's PR 10816 ("the face's
boundary on a joined run is the span's meeting"). The row is pinned to this
reading at every ε (`test_utils::pinned_red::row`), by GREEN's round
10 PR.

## Done when

The two scenes build with the germ's row at `MEET` (or refuse typed), and
the pin comes off; or the germ is shown wrong there and the row says why.
