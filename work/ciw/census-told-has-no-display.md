---
id: census-told-has-no-display
kind: unit
title: Told loses its Display impl; the told-in-the-notation allowlist is deleted
status: open
opened: 2026-12-11
priority: P4
cost: M
design: true
refs: [8965]
---

From PR 8965 (Q7d, Ev: direction approved). Remove `impl Display for Told` (`crates/geom-core/src/told.rs`) so a quantity is formatted only through a notation, and delete `scripts/gates/told-in-the-notation.sh` and its `.allow`. Find what relies on the plain Display first.
