---
id: a-landed-path-row-holds-two-units
kind: issue
title: a path row made under m beside a typed mm lands holding two units, and its picker reads mixed
status: open
opened: 2026-12-14
priority: P2
cost: M
refs: [path-rows-show-bare-numbers-in-mixed-units]
---


## Finding

What is left of `path-rows-show-bare-numbers-in-mixed-units` after PR
9033. A pending path row now names the units its values are held in
(`HeldArgs::unit` → `held_units`). It reads `x = 15 y = 0  mm, m` when
x was typed in mm and y was defaulted under m.

Once the profile lands, the row's unit picker reads `mixed`
(`crates/viewer/src/pane/properties.rs`, the "mixed" picker label). The
row holds two units because a row made in a field is written in the
notation that field showed. That is review 6302's rule, guarded by
`review_6302_a_fresh_row_lands_in_the_notation_it_was_made_in`.

PR 9033's first cut wrote fresh rows in the author's unit. It broke
that test and was reverted. The author's unit now applies only to a
whole new loop.

## Question

Which unit does a defaulted field take, beside a typed one in the same
row? Two candidates:
- the typed field's unit;
- the notation the defaulted field was showing (the current rule).

The answer has to square with review 6302's rule, so read where that
rule was decided (`git log -S'review_6302'`) before changing it.
