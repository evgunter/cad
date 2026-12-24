---
id: seven-more-pncad-py-doors-project-through-wide-positional-tuples
kind: issue
title: pncad-py — seven more refusal doors project their payload through a positional tuple of six or more Py<PyAny> slots
status: open
opened: 2026-12-05
priority: P4
cost: M
---

## Finding

Found by the sweep in `bind/persist-err-named-fields`, which lifted
`persist_err` (`crates/pncad-py/src/py/doc.rs`) off a 14-slot
positional tuple onto `crate::persist_payload::PersistPayload`, a
named-field record built by one exhaustive match outside `py/`.

The same defect stands at seven more doors: each binds a tuple of
`Py<PyAny>` from a `match` over the kernel refusal, one row of `none()`
calls per arm, so two slots transposed within an arm are invisible to
the compiler (one type), to a reviewer (a column of `none()`), and to
the tag guard (`variant` is still right). Widest first:

| door | file | slots | `none()` calls |
|---|---|---|---|
| `parse_err` | `crates/pncad-py/src/py/expr.rs` | 10 | ~69 |
| `frame_err` | `crates/pncad-py/src/py/place.rs` | 9 (five of them `f64`s side by side: `margin`, `margin_low`, `margin_high`, `zero`, `escalate`) | ~31 |
| `readback_err` | `crates/pncad-py/src/py/readback.rs` | 8 | ~55 |
| `stl_err` | `crates/pncad-py/src/py/mesh.rs` | 7 | ~41 |
| `split_err` | `crates/pncad-py/src/py/refactor.rs` | 6 | ~29 |
| `inline_err` | `crates/pncad-py/src/py/refactor.rs` | 6 | ~20 |
| `workspace_err` | `crates/pncad-py/src/py/store.rs` | 6 | ~14 |

None was audited for an actual transposition; that audit is part of
the fix, as it was for `persist_err` (whose arms were all correct).

## The shape of the fix

`crate::edit_payload`, `crate::check_payload`, `crate::mate_payload`,
`crate::pick_payload` and now `crate::persist_payload`: a
`#[derive]`d record with a `NONE` constant, filled per arm with
`..none` so each value sits beside its attribute's name, built outside
`py/` so the default build compiles the exhaustive match and
`src/tests.rs` can pin every arm's values, including the arms no Python
door reaches.

## Not in this row

Narrower projections of the same shape (two to five slots), where a
transposition is still possible but each arm is short enough to read:
`flatten_err`, `update_err`, the second `split_err` match
(`refactor.rs`), `eval_err`, `name_fault_err` (`expr.rs`),
`handle_err` (`step.rs`), `name_lookup_err`, `node_pick_err`,
`hit_test_fields` (`pick.rs`), `product_fields` (`assembly.rs`),
`fault_err`, `mc_err` (`analysis.rs`), `range_err` (`range.rs`).
Fold them in where a fix to a wide door touches the same file.

- 2026-12-24, tracker clean-up: P4, from P3: it improves the code or its own guards, and no caller meets it.
