---
id: main-red-the-binding-census-does-not-list-tangentreading
kind: issue
title: Main is red: the binding census does not list TangentReading
status: open
priority: P1
cost: E
opened: 2026-12-24
---

## Finding

Found on PR 10516, after a merge of main at `dae5d3d4e81`. The python
suite's `crates/pncad-py/tests/test_binding_census.py`
`TestBindingCensus.test_every_curated_name_is_bound_or_listed` fails
with `['TangentReading'] != []`.

The cause, read from the code (the suite was not run on main itself):
commit `7e470442ea3` re-exports `TangentReading` at
`crates/pncad/src/analysis.rs:172`. No file under `crates/pncad-py`
names it, so it is neither bound nor on the census's lists. PR 10516
does not touch either file's part in this. The precedent is
`main-red-the-binding-census-does-not-list-openpath`.

**Done when** `TangentReading` is bound, or listed in the census with
the family it belongs to.
