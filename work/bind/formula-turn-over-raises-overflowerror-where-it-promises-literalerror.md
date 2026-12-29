---
id: formula-turn-over-raises-overflowerror-where-it-promises-literalerror
kind: issue
title: Formula.turn_over raises OverflowError for a negative or 2^64 denominator, where its doc promises LiteralError
status: closed
opened: 2026-12-25
priority: P4
cost: E
branch: embedsmooth/quick-bindpy
closed: 2026-12-26
pr: 11454
---

Found by inspection; not run.

`Formula.turn_over` (`crates/pncad-py/src/py/expr.rs`, `fn turn_over`)
takes `den: u64`. `Formula.turn_over(-4)` and `Formula.turn_over(2**64)`
therefore fail in PyO3's argument extraction, with `OverflowError`,
before the kernel is asked. Its docstring and the stub promise
`LiteralError` (`constant_out_of_range`) for a denominator of zero or
past 2^53, and `2**64` is past 2^53.

`Formula.ratio`, beside it, extracts any Python int and refuses typed;
`test_a_ratio_out_of_range_refuses` in
`crates/pncad-py/tests/test_expressions.py` pins "never an
`OverflowError`" for it. `turn_over` should read its denominator the
same way, with rows for `-4` and `2**64`.

## Closed

`turn_over` reads its denominator through `wide_int`, as `ratio` does, and
refuses with `LiteralError`. `test_a_turn_over_out_of_range_refuses` in
`crates/pncad-py/tests/test_expressions.py` holds it, with `-4` and
`2**64` among its rows. The same gap in `Formula.count` is
`formula-count-says-total-and-overflows-past-an-i64`.
