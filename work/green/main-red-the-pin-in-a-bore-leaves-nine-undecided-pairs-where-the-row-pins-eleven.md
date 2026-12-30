---
id: main-red-the-pin-in-a-bore-leaves-nine-undecided-pairs-where-the-row-pins-eleven
kind: issue
title: Main red: the pin in a bore leaves nine undecided pairs, where the row pins eleven
status: open
opened: 2026-12-26
priority: P4
cost: E
---


`coincidence_door::a_pin_in_a_bore_is_a_contact_the_census_cannot_look_at`
(`crates/editor-core/tests/coincidence_door.rs`), a slow row, is red on main at
a76b68e9295 and at 534930f8b2b: `CensusUndecidable` 9, where it pins 11.
`UnrecordedContact` is 7 as before.

**What moved.** Two undecided pairs are no longer said. Which two was not read.
The row's own point holds: the press fit's two walls are still an undecided pair
and the clearance fit's are not, since both are asserted before the count.

**Which commit** is not bisected. PR 11233 (aacd22419c6, "whether something parts
a pair is one question at the backstop") is the suspect, as in
`work/green/main-red-the-block-across-a-plates-arm-is-said-a-rest-and-no-longer-undecided.md`.

**To settle.** Name the two pairs, see that something does part each, and pin 9.
