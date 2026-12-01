---
id: main-red-a-cones-frame-census-reads-30-against-its-pin-of-29
kind: issue
title: Main red (to be confirmed on main's tip): topo's cone frame census reads 30 queries against its pin of 29 (KEPT_CONE), at three eps, on a tree holding main at ca6b6414cf
status: open
opened: 2026-12-01
priority: P0
cost: E
---


Filed by the ONEROUND orchestrator on 2026-12-01.

`topo ruled_region::ruled_region_rows::a_cones_circle_legs_read_no_chart_frame_at_the_escalation` fails at the default ε, 1e-6 and 1e-12: "queries a frame answers at the escalation: left 30, right 29" (`crates/topo/src/ruled_region_rows.rs`, the assertion on `KEPT_CONE`). Seen in the hosted `test (kernel)` job of PR 7634's branch at `a2e13d2940` (job 142501299111), a tree that holds main at `ca6b6414cf` and ONEROUND's PR 7931.

**Likely cause, not yet confirmed on main's own tip:** two merges met. ONEROUND's PR 7543 (`conic-pair-readers`, merged `a956fd3f7e` at 07:02Z) pinned the count at 29 on a tree with main at `01a7677b96`; ONEHOME's PR 7659 (`onehome/anchor-at-a-point`, merged `ca6b6414cf` at 07:41Z) landed 39 minutes later on a hosted run that cannot have held that pin. The count is a census of edge queries where one chart frame answers and another refuses (fewer is better; a query that answers AGAINST another frame would be a wrong answer, and none did at 29).

**With** PR 7543's lane (asked at 09:23Z): run the row and its torus twin on main's tip, say which merge moved it and what the thirtieth query is, and re-pin with its account on `oneround/kept-cone-count` if it only answers against a refusal; if it answers against another frame, it is not re-pinned and goes to ONEHOME.
