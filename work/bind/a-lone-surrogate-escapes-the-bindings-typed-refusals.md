---
id: a-lone-surrogate-escapes-the-bindings-typed-refusals
kind: issue
title: A lone surrogate in a Python str raises UnicodeEncodeError at extraction, not the door's typed refusal
status: closed
opened: 2026-09-29
closed: 2026-12-24
priority: P4
cost: M
---

Found by the review of `edit/param-name-door` (PR #3164), probe
`test_a_lone_surrogate_refuses_as_the_name_door` on
`review/paramname-rev`.

## The finding

A Python `str` may hold a lone surrogate (`"\ud800"`); a Rust `&str`
or `String` cannot. pyo3's argument extraction encodes the `str` as
UTF-8 before the method body runs, so the call raises
`UnicodeEncodeError` ("surrogates not allowed") and the door's own
typed refusal is never asked.

Measured on the PR's wheel:

- `ParamName("\ud800")` raises `UnicodeEncodeError`, not `EditError`
  with `variant == "param_name_not_an_identifier"`
  (`crates/pncad-py/src/py/doc.rs`, `ParamName::new`, which takes
  `name: &str`).
- `Doc("\ud800")` raises `UnicodeEncodeError` too
  (`crates/pncad-py/src/py/doc.rs`, `Doc::new`, `label: Option<&str>`).

It is binding-wide, not `ParamName`'s: every `#[pymethods]` or
`#[pyfunction]` parameter typed `&str` or `String` has it (`load`'s
`text: &str` in the same file, and the other `&str` parameters across
`crates/pncad-py/src/py/`).

## What a fix has to decide

Whether an unencodable `str` is a boundary refusal of its own (one
typed arm at the extraction, e.g. by taking `&Bound<PyString>` and
converting with a mapped error, shared by every text-taking door), or
whether `UnicodeEncodeError` is the accepted Python-side answer and the
stub says so once. The binding's census
(`crates/pncad-py/tests/test_binding_census.py`) is where a typed
answer would be pinned per door.

- 2026-11-03 — moved from LIB to BIND by `git mv` when LIB closed, id and body unchanged (LIB had three P1 rows left behind 124 closed ones; its library-door rows went to PYDOOR, opened for them, and its tag, stub, census and projection rows to BIND; Ev, in chat).

## Closed (2026-12-24, tracker clean-up): not wanted

The call is refused before the body runs, with Python's own `UnicodeEncodeError`, which says what is wrong. Wrapping every `&str` argument on the surface to change the class of that error costs more than it gives.
