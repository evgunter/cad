---
id: north-star-audit-verb-list-names-arc-continue
kind: issue
title: docs/guide/north-star-audit.md's verb list still names arc_continue after BOOL-10 retires it
status: closed
opened: 2026-09-08
closed: 2026-12-03
pr: 8176
refs: [2135]
priority: P4
cost: E
---

Reported by BOOL-10's class sweep (PR 2135; the guide is LIB's, so the
unit reported rather than edited): `docs/guide/north-star-audit.md:157`
lists `arc_continue` among the path verbs. BOOL-10 removes the verb
(`arc_to(spec.split(n))` is the declared-tangent-joints arc form that
replaces its one authored use); `docs/GUIDE.md`'s pip-ball example was
re-authored in the unit because it is an executed block. The audit line
is prose and wants the same re-spelling once BOOL-10 merges. Difficulty
XS.

## Closed

`arc_continue` is dropped from the verb list in `docs/guide/north-star-audit.md`. BOOL-10 removed the verb, and the other verbs on the line are still served (`tangent_arc_to` checked in `py/path.rs` and `pncad.pyi`).
