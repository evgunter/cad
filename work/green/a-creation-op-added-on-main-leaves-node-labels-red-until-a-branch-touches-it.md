---
id: a-creation-op-added-on-main-leaves-node-labels-red-until-a-branch-touches-it
kind: issue
title: node_labels' creation roster is closed by a hand-kept sample list in the slow set, so a creation op added on main leaves it red until a branch touches the row
status: dispatched
opened: 2026-12-04
priority: P3
cost: E
branch: green/main-reds-1210
pr: 8884
---

Found by the review of PR 8219. `node_labels::every_creation_labelled_is_one_undo…` (`crates/viewer/tests/`) checks that its hand-written sample set equals the creation roster (`gesture_table::every_op`, `assert_eq!(sampled, roster)`), so a new creation op reddens it. But the row is in the slow set (`.config/nextest.toml`), which runs on a PR only when the PR touches the row. So DOORS' PRs 8207, 8218 and 8225 (`AddTube`, `AddHollowTube`, `AddLoft`) each merged green and left main red, until PR 8219 happened to touch the row. `work/ciw/` already holds the general gap (an edit that a slow test depends on does not select it). This row asks for the local fix: build the samples from the roster (a per-op sample function that the compiler keeps exhaustive, as `gesture_table`'s is), or move the roster check out of the slow test into a fast one.
