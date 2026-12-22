---
id: the-pick-fuzzer-expects-no-ambiguous-pick-at-coarse-eps
kind: issue
title: The pick fuzzer expects no Ambiguous pick, and at eps 1e-6 a seed aims within the band of an edge
status: open
opened: 2026-12-21
---

Found on PR 9696's gate (`boxfinish/drive-totals`, head `7c01f409`),
whose diff does not touch picking. The row reproduces locally on that
head:

    CAD_FUZZ_SEED=0x38ea01570dfdf287 CAD_TOLERANCE_EPS=1e-6 \
      cargo nextest run -p editor-core --test all \
      -E 'test(=gui1_pick_r2::pick_face_agrees_with_an_independent_brute_force_nearest_hit)'

`gui1_pick_r2::pick_face_agrees_with_an_independent_brute_force_nearest_hit`
(`crates/editor-core/tests/gui1_pick_r2.rs`) takes
`pick_face(..).expect("evaluated targets never error")`. Under this
seed at ε = 1e-6, a ray meets the extrude at
`(0.0669, 0.99995, 0)`, within the band of the edge between its start
cap and a lateral leg. `pick_face` (`crates/editor-core/src/resolve/pick.rs`)
then answers `Ambiguous { hits: [Cap(Start), Lateral(.. Leg)] }`, as a
tolerant pick should. The fuzzer's premise that an evaluated target
never errors does not hold once ε is coarse enough for a random aim
to land in an edge's band.

**Done when** the row reads an `Ambiguous` answer whose hits include
the brute force's face, within the band, as agreement (or counts it as
a stated outcome), and this seed is pinned as a deterministic row
beside the change.
