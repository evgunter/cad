---
id: a-revolves-class-no-record-holds-refuses-untyped
kind: issue
title: A revolve's class no record holds refuses untyped: the closing merge's as MergeUndecided, the half revolve's as an Euler operation's
status: open
opened: 2026-12-11
priority: P3
cost: E
---

Found by ONEROUND on 2026-12-05 (PR 8330, since retired, typed both) and re-read against `origin/main` at `c87e3da600` on 2026-12-11.

## The defect

A partial revolve has two places where a class no record holds refuses, and neither reaches the user as a revolve refusal that says so.
- **The closing merge's `MergeCoplanarError::ClassUnheld`** is folded into `RevolveError::MergeUndecided` (`crates/sweep/src/revolve/partial.rs`, the `map_err` in `closing_merge`). Its name says undecided where the run may have been ruled out definitely.
- **The half revolve's `EulerOpError::ClassUnheld`**, from `topo::Body::one_record_across`, travels through `?` into `RevolveError::Op`, rendered "an Euler operation refused".

## Owed

A `RevolveError` arm for each (or one, carrying which), with the class's own lever and the editor's concision row (`refusal_concision_chains`) covering it; a Python tag for each new arm. No in-box body reaching either is known: the half revolve's caps are one plane turned by pi, about 1.2e-16 rad off.
