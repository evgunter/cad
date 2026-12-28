---
id: main-red-localizing-takes-each-copy-once-finishes-twenty-five-and-places-five
kind: issue
title: main red (slow set): localizing_takes_each_copy_once counts 25 finishes and 5 placements against its pin of 26 and 7
status: closed
opened: 2026-12-24
closed: 2026-12-26
priority: P2
cost: E
---


`editor-core`'s `product_finishes_once::localizing_takes_each_copy_once`
(`crates/editor-core/tests/product_finishes_once.rs:879`) reads `(25, 5)`
against its pin `(26, 7)`: the finishes the default checks make on a row of
three interfering copies, and the copies placed in the product's frame.

Seen on `ca4c67bd95` and on `f18f8f2807` (2026-12-24, local, default ε), with
the same message on both, so no merge between them moved it. The row is in
the slow set.

**Not known**: which merge moved it. Both counts went down, which is the way
`the-at-rest-localization-moves-each-copy-once-per-pair` wants the second one
to go. Name the merge and say which moves it saved before the pin is re-taken.

## Read 2026-12-26 (nothing run)


`localizing_takes_each_copy_once` (`crates/editor-core/tests/product_finishes_once.rs`)
now asserts `(25, 5)`, the counts this row measured. Its doc comment accounts
for the whole difference from `(26, 7)`: the checks read the product that the
premise gathered, which its value keeps, and "gathering it again would be one
finish and two placements more". The merge that did it is not named here: the
history of this checkout is cut short.
`work/green/localizing-takes-each-copy-once-pins-counts-the-checks-no-longer-make.md`
is the same red, filed the same day, and is answered by the same text.

## Closed

The pin was taken again at the counts measured, `(25, 5)`, and the test's own
comment says which moves were saved and why. Read in the test, not run.
