---
id: python-writes-repetition-through-doc-each-and-binder-presets
kind: issue
title: Python writes repetition through Doc.each, and its pattern presets write the binder
status: closed
opened: 2026-11-23
closed: 2026-12-04
---

PR 7506 (the kernel binder build) gives Python only `DocEdit.set_yields`.
Every Python test that patterns writes its yields by hand: for example
`crates/pncad-py/tests/test_pattern.py` `row_of` and
`crates/pncad-py/tests/bench_scene.py`. The Node pattern writers
(`crates/pncad-py/src/py/doc.rs` `Node.linear_pattern`, `grid`,
`circular_pattern`, `bolt_circle`) author one placement and no binder.

The design (`work/formwords/a-family-read-at-a-body-seat-maps-implicitly.md`,
Python bullet) asks for the following:

- `doc.each(N, lambda k: …)`, `doc.each(holes, lambda k: …)` and
  `with doc.each(N) as k:`.
- Preset writers that write the binder.

The next FORMWORDS PR builds these, stacked on 7506: branch
`formwords/binders-py`, held until 7506 lands.

## Closed (2026-12-04)

Built on `formwords/binders` (the Python binders PR):
- **`Doc.each`** (`crates/pncad-py/src/py/each.rs`). Each form writes
  one binder in one action:
  - `doc.each(n, body)`, and `doc.each((m, n), body)` for one binder of
    several indices;
  - `doc.each(family, body)`, lockstep over the family's own keys;
  - `with doc.each(n) as k:`, whose yields are the block's ends.
  A raise or a refusal leaves the document as it was.
- **The preset writers** `Doc.linear_pattern`, `grid`,
  `circular_pattern` and `bolt_circle` each write the binder around one
  placement.
- **Rows:** `crates/pncad-py/tests/test_binders.py`.

`python-and-pncad-still-spell-an-index-within-another` stays open:
`VarDecl.index(count, within=…)` and `pattern::index_decl`'s `within`
are untouched here.
