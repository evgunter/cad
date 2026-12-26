---
id: the-pick-fuzzer-expects-no-ambiguous-pick-at-coarse-eps
kind: issue
title: Two pick fuzzers expect no Ambiguous pick, and at eps 1e-6 a seed aims within the band of an edge
status: open
opened: 2026-12-21
priority: P2
cost: E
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

## Merged from `the-cursor-sweep-reds-on-a-cursor-over-an-edge-at-eps-1e-6` (2026-12-24, tracker clean-up)

`viewer::all review_gui2_r2::cursors_across_the_pane_never_disagree_with_the_id_map` (`crates/viewer/tests/review_gui2_r2.rs`) unwraps its pick with `.expect("no refusal")`. At `CAD_TOLERANCE_EPS=1e-6 CAD_FUZZ_SEED=0xf14c4e403a69151a` (effort 1; run 47724856629) a cursor's ray meets a slab beside the vertical edge at x = 0.03, y = 0.02, and answers `Ambiguous` with the two lateral faces there, 9e-6 apart along the ray. It was not replayed. The sweep takes `Ambiguous` as a stated answer in the same change, with this cursor pinned as a deterministic row.
