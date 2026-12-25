---
id: topo-rows-that-pass-on-either-arm-of-a-build
kind: issue
title: Topo rows named for a sound or exact answer pass on a refusal, and three on an unread build
status: open
opened: 2026-12-25
priority: P3
cost: E
---

## Finding

Each row below matches on a door's result and accepts every refusal, so
a door that began to refuse all of its inputs would leave it green; some
also accept a build that they do not read. Found by reading; nothing was
run, so which arm each takes today is not recorded here. The same shape
in another crate is
[sweep-rows-that-claim-a-build-pass-on-any-refusal](sweep-rows-that-claim-a-build-pass-on-any-refusal.md).

- `m3_pr6_saddle::tilt_sweep_no_silent_mispair`
  (`crates/topo/tests/m3_pr6_saddle.rs`): "no silent wrongness" over 24
  tilts. The success arm is `Ok(_) => {}`, which takes
  `BooleanResult::Empty` for a union and reads no volume; the last arm is
  `Err(_) => {}`. Only `PairingMismatch` reds. The row above it computes
  the closed form this one lacks, by clipping the tilted cube to the
  L-prism's two boxes.
- `join1_r2_topo_probes::r2_multi_spike_corner_meet_is_tier_three`
  (`crates/topo/tests/join1_r2_topo_probes.rs:12`): the header says "the
  newly building" meet is held to tier 3′ and its volume. A refusal is
  printed and passes, and so does `Ok(Empty)`. The least volume wanted of
  its six cells is 0.5, so an empty answer is a wrong one in all six.
- `corner_table::corner_aligned_leg_interval_refuses_or_exact`
  (`crates/topo/tests/corner_table.rs`): the build arm asserts tier 2 and
  no volume, so "exact" is not checked, and any refusal passes. The `f64`
  row beside it holds the volume to `TOP_VOL + PER_LEG_GAIN`.
- `review_m3_pr1::merge_coplanar_full_plateau_atomicity`
  (`crates/topo/tests/review_m3_pr1.rs:1257`): prints whether the merge
  succeeded or refused and passes on both.
  `merge_coplanar_annulus_and_value_equal_center_make_one_face`, in the
  same file, unwraps the merge of the same plateau with a differently
  described centre, so a refusal here would be a regression.
- `review_m3_pr1::merge_coplanar_nan_payload_debug_collision` (same file,
  `:1184`): the doc says that per-component `to_bits` equality keeps the
  two NaN planes apart and calls the empty-groups arm required; the row
  accepts any `Err` too. The merge now decides by one key or by the
  carriers' margins (`crates/topo/src/merge_faces.rs:19`), so the
  mechanism that the doc names is not the one that answers.

## What a unit here owes

Per row, run it at each ε row to see which arm answers, then assert that
arm: `Empty` as a failure and the volume in the first three, the merge's
success and its one group in the fourth, the typed outcome in the fifth.
Where a refusal is a legitimate answer at some ε, name its kind, and
floor the builds.
