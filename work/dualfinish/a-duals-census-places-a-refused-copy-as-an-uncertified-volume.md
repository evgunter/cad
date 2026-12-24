---
id: a-duals-census-places-a-refused-copy-as-an-uncertified-volume
kind: issue
title: A dual's census places a point containment refused for want of the body's copy as an uncertified volume
status: open
opened: 2026-12-13
priority: P4
cost: E
---


Found by the review of `the-piece-sort-reads-shell-roles-at-a-dual-on-the-value-channel` (`boxfinish/piece-sort`).

`census.rs`'s `Undecided::of_point_in_solid` places `PointInSolidError::BaseUncopied` (a dual's side at infinity, refused because the base refused the body's copy) as `Undecided::VolumeUncertified`, whose words say a solid's volume could not be certified. It is the flattening that unit removed from `solid_contain::volume_refusal`, one door down.

**Why it stays for now:** no census runs at a dual (a dual's `census_at_rest` and `flush_at_rest` are empty), so nothing reaches this arm. The switch (`a-replay-finish-admits-a-body-the-builds-own-finish-refuses`) runs the base's census on the body copied out, where the copy has already been made, so no copy refusal can arise there either.

**What would close it:** carry the copy's reason through `Undecided` as an arm of its own, the day a census runs at a dual; or delete the arm by bound once the switch makes a dual census impossible.

- 2026-12-20 — moved from BOXFINISH to DUALFINISH by the track split (BOXFINISH log, 2026-12-20).

## What remains (2026-12-24, tracker clean-up)

The switch landed (PR 9610): a dual's census is its base's, run on the body copied out, so the arm in `crates/topo/src/census.rs` (`E::BaseUncopied`) is reached by nothing. Delete it by bound, or give it its own words. Moved from P3 to P4, since no user meets it.
