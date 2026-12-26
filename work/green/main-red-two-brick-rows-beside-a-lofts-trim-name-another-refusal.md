---
id: main-red-two-brick-rows-beside-a-lofts-trim-name-another-refusal
kind: issue
title: Main red: two slow rows of a brick beside a cut loft's trim refuse CurvedBooleanUnsupported where they pin CurvedPierceEscalated
status: open
opened: 2026-12-26
---

`crates/sweep/tests/a_brick_through_what_a_cut_took_from_a_loft.rs:310`, two
rows of the slow set, red on plain main `9916f45400a` (2026-12-26, local,
default ε, `--ignore-default-filter`):

- `an_edge_beside_the_trim_has_its_outcome`: `beside, along, 0 zeros, order 0`
- `an_edge_ending_on_the_trim_or_along_it_refuses`: `along, up, 0 zeros, order 0`

Each reads `CurvedBooleanUnsupported` where `CurvedPierceEscalated` is pinned.
Each stops at its first pose that differs, so later ones may differ too. Not
bisected. A refusal for a refusal: no body is wrong here.

Found by SECTARMS on PR 11433, whose branch reads the same.
