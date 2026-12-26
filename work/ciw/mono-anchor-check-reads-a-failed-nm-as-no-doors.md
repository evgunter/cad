---
id: mono-anchor-check-reads-a-failed-nm-as-no-doors
kind: issue
title: check-mono-anchors.py reads a failed nm on editor-core's rlib as an rlib that defines no anchored door
status: open
opened: 2026-12-25
priority: P4
cost: C
---


`scripts/check-mono-anchors.py:47`, `defined`, runs `nm -C --defined-only`
with `check=False` and returns its stdout, dropping the exit status. When `nm`
fails on an editor-core rlib (a truncated or unreadable file, a killed `nm`),
`doors` sees no symbol and `main` prints "check-mono-anchors OK ... none of N
editor-core rlib(s) defines one".

The verbs side is guarded: the check is red when no verbs rlib defines an
anchored door, so an `nm` that is missing or never demangles is caught. What is
not caught is a failure on the editor-core file alone. No such run has been
seen; this is from reading the code.

The fix: raise on a nonzero exit. On this box `nm` exits 0 on a libserde rlib,
its symbol-less `lib.rmeta` members included. Whether the hosted runner's `nm`
does too was not checked, and it decides whether `check=True` is enough.
