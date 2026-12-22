---
id: spare
kind: program
title: SPARE — single rows taken from other tracks, one at a time, on leftover usage
status: active
opened: 2026-12-17
group: infra/spare
prefix: spare/
tag: (SPARE orchestrator)
paths: []
keep_out: [this program claims NO paths - each row it holds is claimed from another program by git mv and is worked on that program's ground, a row is taken only when it needs no designer and no dual review]
---

A track with no charter of its own, opened so a short sitting can spend
the week's leftover usage without starting an orchestrator on a full
program (Ev, in chat, 2026-12-17). The sitting takes one dispatchable
row at a time from another program (P0 and P1 first), moves it here by
`git mv` in the PR that carries it, and runs the whole unit — implement,
review, merge — before taking the next, so that an exhausted budget
interrupts at most one row.

Rows are chosen for being doable without designers and without a dual
review. A row taken from a program with an orchestrator on it leaves a
note on that program's log. Plan: `work/spare/plan.md`.
