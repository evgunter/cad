---
id: a-draft-in-a-cavity-that-follows-its-walls-costs-their-square
kind: issue
title: A draft whose part sits in a cavity that follows it wall for wall costs the square of the walls
status: open
opened: 2026-12-29
priority: P3
---

PR 11330's draft reads what each drafted wall adds against the solids beside
it (`crates/topo/src/draft/added.rs`). Where a part of 160 drafted walls sits
in a cavity that clears it, that costs 1.04 to 1.06 times the draft alone.
Where the cavity follows the part wall for wall, it adds 0.9 to 1.8 s at 160
walls, about the square of the walls. The figures are in that PR's body.

**Band.** P3: a cost at a size that no document of ours has. The answer is
right.

**Done when** a wall is read only against the faces near what it adds, and the
draft in a cavity that follows it costs under twice the draft alone at 160
walls.
