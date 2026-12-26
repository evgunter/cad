---
id: a-family-of-n-members-is-read-whole-for-each-member
kind: issue
title: Gathering and picking one family of n members reads the whole family for each member
status: open
opened: 2026-12-25
priority: P2
---


A document that stands one pattern of n copies in the world, opened, with
the time of each stage in seconds (release build, one run each, nothing
else building). Four times the copies would be four times the time.

| stage | 400 | 800 | 1600 | 3200 | 1600 over 400 |
|---|---|---|---|---|---|
| gather, a block | 0.50 | 1.21 | 3.53 | 9.58 | 7.1 |
| pick index, a block | 0.48 | 1.78 | 6.72 | 26.6 | 14 |
| gather, a tube | 6.98 | 14.6 | 34.4 | | 4.9 |
| pick index, a tube | 0.71 | 2.36 | 9.08 | | 13 |

The evaluation of the same documents is in step. What is read whole for
each member, off a profile at 1600 blocks:

- **the pick index.** `node_sources` (`crates/editor-core/src/product.rs:558`)
  lists every body of the family and copies its contact records.
  `NodePick::admitted` (`crates/editor-core/src/resolve/pick.rs`) asks it
  for each question of one member's drawn part, and
  `boundary_end_names`, asked once for each boundary, is two thirds of the
  stage.
- **the gather.** `CarriedRows::carry`
  (`crates/editor-core/src/names/defer.rs:385`) walks the family's whole
  table and keeps the rows of one member: nine tenths of the stage.
  `NameTable::of_body` reads one member's rows, without their candidates.

`NameTable::project`, asked with one member's index at
`crates/editor-core/src/eval/wire.rs` and `eval/wire/distribute.rs`, walks
the whole table in the same way.

Done: each stage's time at 1600 is about four times what it is at 400, and
a row that counts holds it, if one can be had with what the code has.
