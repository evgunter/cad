# SKETCHING — the log

## 2026-12-23 — opened

Opened on request in chat, after a survey of what stands between the
kernel and everyday use put the missing constraint sketcher second,
behind blends on curved intersections. Nothing dispatched.
- 2026-12-24 — **From SMOOTH, a crossing on this program's ground:** `smooth/arc-modes-at-directed` has `arc_to` take `Bulge`, `Via` and `Center` from a directed tip, checked against the bound direction. In `crates/viewer/src/sketch.rs`, `Site::place` gives such an arc the shape that leaves along that direction (`Site::aimed`). Filed `an-arc-freshly-placed-to-the-start-is-shaped-to-another-point`. (arc-modes lane)
