---
id: a-third-pattern-forgets-that-a-feature-stands-for-a-left-out-copy
kind: issue
title: A third pattern of a grid leaves out the copies of a member that a feature stands for, since it asks what the grid's copy made and not the row's member
status: open
opened: 2026-12-25
priority: P2
cost: E
---

Found by the review of PR 10938 (its probes `c1` to `c5`). The product is `[…P less P1, sh1]`, `sh1` the shell of `P1`. The first pattern gives `[…G less G[1,0], sh1]`, which is right. A pattern of `G` then leaves out every copy of `G[1,0]`: the product is 42.46 cm³, where the rule (`crates/viewer/README.md`, *Where a new body lands*) gives 46.46.

**Cause.** `stands_there` (`crates/viewer/src/lists.rs`) asks whether another entry is made of the body left out. Here that is `G[1,0]`, and `sh1` is made of `P1`, which `G[1,0]` is the first copy of and stands on.

The same holds for a row that is left out by one key (`…G less G[1]`) while a feature of one of its copies is listed: the next pattern leaves out all of that row's copies, those of the listed one too.

`stands_there` also takes a pattern's first copy as standing on its member, which a slide typed later can undo (`stand_in_for`, `crates/viewer/src/group.rs`, reads the numbers).

**Closes when** a body left out is followed down to what it stands on, as the other entries are, with a row for a third pattern.
