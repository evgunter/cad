---
id: interval-square-allowlists-selftest-reds-on-main-with-one-register-entry
kind: issue
title: interval-square-allowlist.sh --selftest is red on main: its register holds one entry, and the case that removes an entry's file needs a second
status: open
opened: 2026-12-23
priority: P2
cost: E
---

## Finding

`scripts/gates/interval-square-allowlist.sh --selftest` fails on main
(`d32cc713c9`), so `scripts/run-gates.sh --selftest`, the nightly's
`gate-selftests` job, is red:

```
SELFTEST FAILED: interval-square-allowlist PASSED on a planted violation (plant_register_file_gone 0)
```

`plant_register_file_gone` plants every file `CENSUS_REGISTER` names, removes
one, and wants `ABSENT` for it. The gate reports `ABSENT` only while another
registered file is in the tree: a tree that holds none is read as not the
register's own, and passes. `CENSUS_REGISTER` is down to one entry (props
trig, `81389d32fd`, dropped `sin_step`'s), so removing its file leaves none.

The same run prints `line 882: f64: command not found`: a case's description
quotes `` `f64 * f64::EPSILON` `` inside double quotes, so bash runs it. That
one changes only the text.

## Fix

Give the case a register of its own with two entries, as
`census_written_register_case` does for the (file, shape) key, so it does not
depend on how many entries the live register holds. Single-quote the
description at line 882.
