---
id: formula-count-says-total-and-overflows-past-an-i64
kind: issue
title: Formula.count is documented total, and raises OverflowError past an i64
status: open
opened: 2026-12-26
priority: P4
cost: E
---


Found by inspection; not run.

`Formula.count` (`crates/pncad-py/src/py/expr.rs`, `fn count`) takes
`value: i64`, so `Formula.count(2**64)` fails in PyO3's argument
extraction with `OverflowError`. Its docstring and the stub both say
"Total": every integer is a count.

`Formula.ratio` and `Formula.turn_over`, beside it, read any Python int
through `wide_int` and refuse typed. Which is right here is a choice:
the kernel's `Formula::count` takes an `i64` and has no refusal of its
own, so either the binding refuses in the `LiteralError` family or the
two docs state the range.
