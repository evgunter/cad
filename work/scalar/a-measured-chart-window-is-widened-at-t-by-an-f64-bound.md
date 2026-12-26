---
id: a-measured-chart-window-is-widened-at-t-by-an-f64-bound
kind: issue
title: A clearance's chart window is widened at T by the f64 envelope its rows measured
status: open
opened: 2026-12-24
priority: P3
parent: from-computed-claims-a-zero-tangent-at-a-dual
cost: M
---

`crates/topo/src/cover/row_allowance.rs`, `RowAllowance::measured`: the
largest envelope that a face's stored rows hold
(`geom_brep::PcurveCertificate::envelope`, an `f64` bound) enters `T` by
`Real::from_computed`, because the window's fold
(`crates/topo/src/cover.rs`, `PeriodicChartWindow::finish`, `sphere`,
`on_sheet`, `chord_slack`) widens the rows' hull at `T`, and the window it
makes is read at `T` (`window_cover`). `geom-core`'s DL5.2 says that a
bound, and what is computed from it, never becomes a `T`.

**Nothing is wrong today.** The door is on `T: Certifies`, so no dual
holds such a window. At `Sym` the number is an unknown, and proves
nothing. Its two readers are `clearance::window_of`, which reads the
window's ends down to `f64` at once (`within_turn`, `lifted_ends`), and the
depth gap's cover (`census::depth_gap::face_read_within`), which
evaluates the carrier at them.

**What would move it.** The first reader could widen after it reads the
hull's ends, at `f64`, outward: that moves a window's end by a rounding,
and through it the cells. The second needs the cover to take its window's
ends as bounds. The other door, `RowAllowance::decided_within`, is the
band's own width and enters by `BandWidth::at`, a constant's door; it is
not this row's.

Found building
[projected-hull-bounds-are-operands-of-t-arithmetic](projected-hull-bounds-are-operands-of-t-arithmetic.md).
