---
id: python-doors-that-take-a-cancel-token-hold-the-gil
kind: issue
title: run_checks and Evaluation.coincidences poll a cancel token but hold the GIL, so no Python thread can set it mid-call
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Found by inspection; not run.

`run_checks` (`crates/pncad-py/src/py/checks.rs:1230`) hands
`evaluation.stop()` to `product_memo::checks_report`, and
`Evaluation.coincidences` (`crates/pncad-py/src/py/value.rs:2123`)
hands `&self.stop` to `coincide::prove`. Both answer a token set during
the run with `ChecksError` `canceled`. Neither releases the
interpreter, so a Python thread that would call `CancelToken.cancel`
cannot run until the call has returned. The stub says of `cancel`:
"Request cancelation — any thread, any time" (`crates/pncad-py/pncad.pyi:6926`).

To show it: evaluate a document with many instances and `cancel=token`,
start a `threading.Timer(0.05, token.cancel)`, and call `run_checks`.
The timer fires only after the report is returned. A token set before
the call is refused as documented.

The doors that do release it are `evaluate` (`value.rs:3587`),
`monte_carlo` (`analysis.rs:1231`) and `RangeSearch`'s open and step
(`range.rs:964`, `range.rs:988`). The likely fix is `py.detach` round
the kernel call in the two doors, with `Evaluation.gathered`
(`value.rs:1969`) as the shared place for the first. Whether everything
the closures borrow is `Ungil` has not been compiled.

Other long doors take no token but also stop every other Python thread
while they run: `solve_document` (`mate.rs:1156`), which evaluates the
whole document, `Body.tessellate` and the `Body.validate*` family.
Decide them in the same change.
