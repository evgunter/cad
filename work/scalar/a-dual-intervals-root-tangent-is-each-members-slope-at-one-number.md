---
id: a-dual-intervals-root-tangent-is-each-members-slope-at-one-number
kind: issue
title: At Dual<Interval> a stored foot's and crossing's tangent encloses each member's -g_p/g' at the one stored number, not each member's own root's derivative
status: open
opened: 2026-12-13
priority: P2
---


Found by PR 9203's review. At `Dual<Interval>`, the dual side of a stored root (a foot: `geom::one_foot::StoresFoot for Dual<B, D>`, `crates/geom/src/curves/one_foot.rs`; a crossing: `StoresCrossing for Dual<B, D>`, `crates/geom-brep/src/curve_face/store.rs:367`) keeps the base's one admitted number and adds `−g_p/g′` (or `−F_p/F′`) evaluated there. At an enclosure scalar that is an enclosure of each member's slope ratio at the one stored number, not of the derivative of each member's own root, which is what DUAL-DESIGN DL1 says `Dual<Interval>` carries (derivative enclosures). Owed: a ruling on what the stored root's tangent claims at `Dual<Interval>`, or a hull evaluation over the root's enclosure.
