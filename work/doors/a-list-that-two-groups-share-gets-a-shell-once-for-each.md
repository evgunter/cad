---
id: a-list-that-two-groups-share-gets-a-shell-once-for-each
kind: issue
title: A shell comes twice where two groups share one inner list that has its box
status: open
opened: 2026-12-30
priority: P3
cost: E
---

Found by the second look at PR 12199, and measured there by the reviewer: 3.464 boxes.

Two groups of the product each list the same inner list, which has box 1. An add of shell 1 puts the shell in the place of the box in the inner list, and once more in a group: the shell is there twice for one box.

**Cause, read.** `Group::of_beside` (`crates/viewer/src/group.rs`) reads the groups one after another, each with the lists in it, and a list that was read for the first is not read as one that the second has too.
