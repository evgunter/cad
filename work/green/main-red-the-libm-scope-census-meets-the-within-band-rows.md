---
id: main-red-the-libm-scope-census-meets-the-within-band-rows
kind: issue
title: Main's lint is red: the libm scope census does not hold the within-band rows' scope
status: open
opened: 2026-12-26
priority: P0
cost: C
---


`scripts/gates/system-libm-calls.sh` is red on main at `9179b51d5f`:
`crates/geom-brep/src/within_band/rows.rs: 1 allow/expect scope(s) of
clippy::disallowed_methods, pinned at 0`.

PR 11569 (`curve/edge-nurbs`) added the scope (`rows.rs:534`) with no line
for the file in `scripts/gates/system-libm-scopes.counts`, which pins
`within_band.rs` alone. The cure is that line, if the scope is meant to
hide its calls, or the allow taken out. Found by the lane of PR 11591,
whose diff touches neither file.
