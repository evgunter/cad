---
id: python-tests-still-write-a-binders-yields-by-hand
kind: issue
title: Fifteen Python test sites still write a binder's yields by hand instead of Doc.each
status: closed
opened: 2026-12-04
priority: P3
cost: C
refs: [python-writes-repetition-through-doc-each-and-binder-presets]
branch: embedsmooth/quick-formwords
closed: 2026-12-26
pr: 11448
---


Found by PR 8238's review. `python-writes-repetition-through-doc-each-and-binder-presets`
(closed by 8238) named `bench_scene.py` among the sites that wrote their
yields by hand, and they still do. Each declares an index, inserts the
placement, and applies `DocEdit.set_yields`:
- `crates/pncad-py/tests/bench_scene.py:350`
- `crates/pncad-py/tests/test_assembly_author.py:308`
- `crates/pncad-py/tests/test_north_star.py:308`, `:4458`, `:4467`
- `crates/pncad-py/tests/test_pattern.py:418`, `:438`, `:448`, `:462`,
  `:515`, `:530`, `:549`
- `crates/pncad-py/tests/test_selectors.py:262`
- `crates/pncad-py/tests/test_union.py:183`

(`test_north_star.py:4028` only lists `set_yields` as an edit name.)

Writing a binder edit by edit stays public, and a row that tests that door
keeps it. **Done when** every site that only wants a pattern writes it
through `Doc.each` or a preset writer, and each remaining hand-written
site says why it writes edit by edit.

## Closed

PR 11448. Fourteen of the fifteen sites (the list above lacks the grid
read with `less` in `test_pattern.py`) write their binder through
`Doc.each`, `Doc.linear_pattern` or `Doc.grid`. The one left by hand is
`test_a_grid_is_indexed_outer_then_inner` in `test_pattern.py`, which
tests the edit-by-edit form and says so.
