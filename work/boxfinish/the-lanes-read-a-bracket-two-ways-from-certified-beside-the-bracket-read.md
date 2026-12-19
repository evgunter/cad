---
id: the-lanes-read-a-bracket-two-ways-from-certified-beside-the-bracket-read
kind: issue
title: The lanes read a bracket two ways: about 114-167 production lines call Interval::from_certified (capped at Def, no owed marker at Sym) beside the named bracket read
status: open
opened: 2026-12-19
priority: P2
cost: M
---


Found by PR 9104's review (the two-doors unit). It is not that unit's sweep, which named the lanes' generic bracket read and moved nothing else.

The certifying lanes read a value's bracket as an `Interval` two ways:
- **the named read**, `geom_core::scalar_map::Reads::read_brackets`, which is `CertifiedEnclosure::bracket_read` per number. It is the value itself at `Interval`, the inclusion's point at `f64`, and at `Sym` its numeric channel's enclosure, marked owed to `tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it` at its definition;
- **`Interval::from_certified`**, called per number. It caps the decoration at `Def`, and has no owed marker at `Sym`.

The two often meet in one record. For example, `crates/topo/src/cell_region.rs:400` reads a boundary arc's carrier by `read_brackets` and its two parameters by `from_certified`.

**Count.**
- A line count over every crate's `src`, skipping each file's trailing `#[cfg(test)]` module, `*_rows.rs` and test support, finds 114 production lines naming `from_certified`. The reviewers' wider cut found 140 to 167.
- The largest files:
  - `geom-brep/src/ssi/enclose.rs` 29;
  - `topo/src/props/quad_lane.rs` 24;
  - `geom-brep/src/intersect/section_bounds.rs` 11;
  - `geom-brep/src/curve_face/spline_face.rs` 7;
  - `carrier_net.rs`, `edge_nurbs.rs` and `topo/src/clearance.rs` 4 each.
- Some are the bracket read itself (the `QuadLane`'s `lift` pointer, `wiring_rows`-pinned), and some read a value that is no stored record's.

**What would close it.** One spelling of the lanes' bracket read: each site reads its record by `read_brackets`, which is opt-in per record. Where a site needs the decoration cap, a ruling says the cap is read, and the named read takes it. No production reader reads `Def` against `Com` (the two-doors unit's measurement), so the cap is expected to go.
