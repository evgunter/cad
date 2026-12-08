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

**Evidence from the angular cap's unit (2026-12-07, PR 8686).** Both counters now take an angular axis's width from one function, `mesh::sizing::turn_step` (the lesser of the theorem's step and the angular cap, `MAX_ANGULAR_TURNS` of a turn; a step that is not a length passes through for the count to refuse): an edge's carrier through `sizing::turn_count`, a face's lattice through `chart_table::AnalyticRow::axis_count`, each `ceil_count` over it, and the chord schedule's sides through `chords::FaceLattice::widths` (`AnalyticRow::width`), whose widths `Side::asked` hands `chords::axis_count`. So the two spellings still differ in the ceiling and its representation (`usize` with `MAX_COUNT`, `f64` admitting ∞), and no longer in the step they read; the fix above has one input. `scripts/gates/angular-cap-one-home.sh` reds if production code names the cap anywhere else.
