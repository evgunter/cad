---
id: main-red-a-carried-members-census-apart-reads-nothing-with-the-door-shut
kind: issue
title: main red: with the read door shut, the census between carried members 6 cm apart holds nothing where its row pins undecided findings
status: closed
opened: 2026-12-23
closed: 2026-12-24
---


Found by COINCIDE's named-edit lane (PR 9917), running the rows beside
its change.

`editor-core`'s
`a_gather_carries_its_finished_members::at_the_pair_the_census_between_carried_members_finds_the_overlap_in_one_place_and_none_apart`
fails alone at main da90a2b93d's `crates/` (libraries at opt-level 1,
`cargo test`'s harness, 2026-12-23):

> door shut, apart: the census escalates and finds nothing definite: []

(`crates/editor-core/tests/a_gather_carries_its_finished_members.rs:402`.)
The pin wants undecided findings there and the census now holds none, so
two copies 6 cm apart read as apart with the read door shut too. If that
reading is sound the pin is what moves. Which merge moved it is not
bisected. The reading's history is in
`the-census-between-carried-members-at-plain-interval-reads-undecided-for-copies-apart`.

## Closed (2026-12-24, tracker clean-up): fixed

The same red as `work/boxfinish/main-red-a-gather-row-pins-an-undecided-census-that-pr-9898-decides.md`: PR 9898 decides those margins, and PR 10119 re-pinned the arm at an empty census.
