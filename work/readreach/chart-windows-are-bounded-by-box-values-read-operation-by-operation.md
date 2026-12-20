---
id: chart-windows-are-bounded-by-box-values-read-operation-by-operation
kind: issue
title: Chart windows whose bounds come from a box value take the operation-by-operation interval
status: open
opened: 2026-12-06
priority: P3
cost: M
---


Found by the reach census (PR 7852). The reach census (`probe/reach-census.md` on `boxfinish/reach-census` at `365a6b5bc8`, 2026-12-06; read or swept, nothing built) holds the site lists with file and line (B-geom).

Chart windows whose bounds are computed from a box value
(`outer_ends`, `control_hulls`, `witness`, `spline_face`'s isolate
and cuts, `certified_arms`' window) take the operation-by-operation
interval. Loose, never wrong: a window too wide costs subdivision. It
is decided with
`tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it`,
of which it is the cheap end.

Signed: (BOXFINISH orchestrator)

- 2026-12-20 — moved from BOXFINISH to READREACH now that PR 9104 (the two doors) has landed (READREACH plan, "stays on BOXFINISH while PR 9104 edits that row").
