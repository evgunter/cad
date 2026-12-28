---
id: chart-windows-are-bounded-by-box-values-read-operation-by-operation
kind: issue
title: Chart windows whose bounds come from a box value take the operation-by-operation interval
status: closed
opened: 2026-12-06
priority: P3
cost: M
closed: 2026-12-23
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

## Closed (2026-12-23): the bounds are the door's (`readreach/one-view-of-ends`)

Each window named here takes its bounds from `ends`, `bracket_read` or
`Interval::from_certified` of a box value, which at `Sym` are its
expression's enclosure met with its own interval. What is computed from
those bounds past the lift is plain `Interval` still, and is
`tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it`.

**Where the door gives no ends**: a value whose expression holds an
opaque node (an iterate) keeps its own interval's, as before. On curved
bodies that is common, and `an-opaque-value-that-encloses-its-real-over-the-box-is-not-told-from-an-iterate`
is its row.
