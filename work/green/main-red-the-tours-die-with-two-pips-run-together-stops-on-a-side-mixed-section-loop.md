---
id: main-red-the-tours-die-with-two-pips-run-together-stops-on-a-side-mixed-section-loop
kind: issue
title: main red: the tour's die with two pips run together stops on a side-mixed section loop, and its pin says a hole loop
status: open
opened: 2026-12-26
priority: P3
cost: E
---

`editor-core`'s `the_tours_die_with_two_pips_run_together_builds::each_pip_moved_into_its_neighbour_builds_its_union_and_meets_a_fillets_door`
fails at ε 1e-9 on main at 6761066bee0, in 1.1 s. It is in the slow set. The
LEVER lane on PR 11210 found it on 2026-12-26 in its slow rows. It fails there
and on main with the same words.

The row is pinned red on
`work/lathe/the-tours-die-with-a-pip-run-into-its-neighbour-refuses-its-fold-at-member-five-since-7414.md`,
to stop on "hole loop" at member five. It still stops at member five, on another
refusal:

```
the operands' sections could not be joined: null face 1v9 has a side-mixed section loop: its two copies do not read as one above and one below, so which one bounds the result is undecided
```

The commit that moved it was not looked for. `crates/topo/src/boolean/join.rs`
last changed on main on 2026-12-25. Whether the new refusal is nearer the cause
than the old was not looked at either, nor were 1e-6 and 1.37e-12.

**Done** when the pin says what the row stops on, and its row in `work/lathe`
does too, or when the die builds.
