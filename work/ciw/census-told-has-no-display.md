---
id: census-told-has-no-display
kind: unit
title: Told loses its Display impl; the told-in-the-notation allowlist is deleted
status: closed
opened: 2026-12-11
priority: P4
cost: M
design: true
refs: [8965]
closed: 2026-12-16
pr: 9462
---

From PR 8965 (Q7d, Ev: direction approved). Remove `impl Display for Told` (`crates/geom-core/src/told.rs`) so a quantity is formatted only through a notation, and delete `scripts/gates/told-in-the-notation.sh` and its `.allow`. Find what relies on the plain Display first.

**2026-12-16, closed by PR 9462** (merge `8d42c6ecbe`). `Told` has no `Display`, so a quantity is formatted only through `.told_in(notation)`. `scripts/gates/told-in-the-notation.sh` and its `.allow` are deleted. What the gate also read and the compiler does not, an inner sentence with its own `Display` formatted with `{}` in a `tell` body, stays with `work/told/display-on-a-told-sentence-silently-means-canonical.md`.
