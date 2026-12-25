---
id: gate-roster-and-probe-census-have-no-reader-guards
kind: issue
title: probe-suite-census.sh has no guard on its readers: a stage that dies inside a process substitution leaves it reporting over nothing
status: open
opened: 2026-09-10
priority: P3
cost: E
---

## Finding

`scripts/gates/probe-suite-census.sh` reads through process
substitutions, and the shell discards the exit status of every stage inside
one. If `find`, `awk`, `sort` or `gate_grep`'s downstream dies, the census reads
an empty stream and reports over it. On 2026-12-24 the file has no guard
site (`reader_failed`, `gate_reader_died`) and four such reads: the
`mapfile` over `find crates/*/tests`, the `gate_grep -rlF "$CITED_STEP"` loop,
and the two `printf | awk | sort -u` loops over `RUN_FLOOR` and the tally.

The same shape was reproduced in `gate-roster.sh`, which printed OK over a reader
that read nothing. That gate is deleted. Here it is read from the code and
not reproduced.

## Shape

- A guard per stage, `{ cmd || reader_failed "…" "$?"; }`, as
  `viewer-vocab-declared-once.sh` does (PR 2282). Each guard owes a selftest case
  that kills that stage and expects its name.
- Then `grep -n '< <('` over `scripts/gates`, reading each stage: whether this is one
  gate or many is not known. A grep for the guards themselves cannot find a gate
  that has none.
