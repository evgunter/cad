---
id: the-square-gates-self-test-plants-two-register-entries-and-the-register-holds-one
kind: issue
title: interval-square-allowlist's self-test fails: it plants two census-register entries and the register now holds one
status: open
opened: 2026-12-23
priority: P3
cost: E
---


Filed by BOXFINISH from the 2026-12-23 nightly (run 51255719130, main
`d35fffba5b`), reproduced locally at the same main in 7 s:

`SELFTEST FAILED: interval-square-allowlist PASSED on a planted violation (plant_register_file_gone 0)`

The nightly's `gate self-tests (scripts/gates)` job is red with it, on
12-21, 12-22 and 12-23 at least; the two later logs name this one failure.

**Cause (read).** The self-test loops `for i in 0 1` over
`CENSUS_REGISTER`, and `plant_register_file_gone` removes the entry's
file. An entry whose file is gone is reported `ABSENT` only while the rest
of the register is still live. `81389d32fd` dropped the three `sin_step`
entries, which left one, so there is no rest, and the gate passes the
planted tree as it is written to. Index 1 names no entry at all.

**Fix.** Plant a register of the self-test's own (the gate takes
`--register FILE`) instead of reading the live one, so that the cases do
not depend on how many real entries there are. Loop over that register's
own indices.

**Beside it:** the same run prints `line 882: f64: command not found`. The
`gate_selftest_passes` text there spells `` `f64 * f64::EPSILON` `` with
backticks inside double quotes, so the shell runs it. Quote it singly.
