---
id: chords-axis-count-and-sizings-ceil-count-are-two-spellings-of-one-count
kind: issue
title: chords' axis_count and sizing's ceil_count are two spellings of one step-to-count rule, and the schedule carries counts as f64
status: open
opened: 2026-12-07
priority: P4
cost: M
refs: [8331]
---


From the second review of the near-pole-circle unit (PR 8331), style lane, both findings *likely*; not taken in that unit's fix pass because neither is wrong today and the change reaches the search's representation.

- `mesh::chords`'s `axis_count` beside `mesh::sizing::ceil_count`: two spellings of one step check and one ceiling. `axis_count` is in `f64`, admits ∞ and has no cap; `ceil_count` is in `usize` with the cap. A comment at `axis_count` says it refuses "as `ceil_count` refuses it"; nothing holds the two to each other.
- `mesh::schedule` carries chord counts as `f64` through the search (`Partition`'s pieces), orders them in the heap by `to_bits`, and casts at the end. The bit ordering is right for non-negative finite values and rests on a comment.

## Fix

One home for the step-to-count rule, which `axis_count` calls; and counts carried as integers through the search, with "no count" a variant rather than ∞, if that reads better once the first is done. A row per refusal the single home makes.

**Read again after the angular cap's unit lands** (`the-angular-cap-is-a-width-off-the-round-fractions-of-a-turn`): it routes every angular count through one function in `sizing`, which may take the first bullet with it.
