---
id: main-red-the-block-across-a-plates-arm-is-said-a-rest-and-no-longer-undecided
kind: issue
title: Main red: a block across a plate's arm is said to rest on its top, where the slow row asks for an undecided pair
status: open
opened: 2026-12-26
priority: P4
cost: E
---


`cross_solid_apart::a_block_over_a_plates_top_still_refuses`
(`crates/sweep/tests/cross_solid_apart.rs`), a slow row, is red on main at
a76b68e9295 and at 534930f8b2b, on its first scene, "across the arm, the base".

**What moved.** The plate's top against the block's base. The row asks for a
`CensusUndecidable` on the pair. The census now says `UnrecordedContact` of it,
a `ConformalPatch` of class `Rest`, and the undecided finding is gone.

**The new answer is right.** The block stands on `z = 1`, the plate's top, over
part of its arm, so the two do rest on each other there. The block's walls are
still said undecided against the top.

**Which commit** is not bisected. PR 11233 (aacd22419c6, "whether something parts
a pair is one question at the backstop") is the suspect: it drops an undecided
finding on a pair that something parts, and it is in both commits above.

**To settle.** Ask the row for the rest on the pair, and keep the undecided walls.
Its later scenes have not been read, since the first stops it.
