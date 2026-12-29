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
- **114 production lines, by this cut.**
  - The pattern: a line containing the substring `from_certified` (not `fn from_certified`), over every `crates/*/src/**/*.rs` tracked file, skipping:
    - comment lines (those starting `//`);
    - each file's lines from its first top-level `#[cfg(test)]` followed by a `mod` line to its end;
    - files named `*_rows.rs`, or with `test_support` in their path.
  - What it cannot match:
    - a call wrapped onto a second line after the name (counted once, on the name's line);
    - a re-exported or aliased name (`use … as …`);
    - production code after a file's first test module;
    - test code that is not in a trailing module (a `#[cfg(test)]` fn or impl mid-file is counted as production).
  - **The reviews' 140 to 167** came from cuts that keep more files (`*_rows.rs` aside or not) and count a mid-file test region differently, so the true production count lies in that range or near 114, depending on those two choices.
- The largest files:
  - `geom-brep/src/ssi/enclose.rs` 29;
  - `topo/src/props/quad_lane.rs` 24;
  - `geom-brep/src/intersect/section_bounds.rs` 11;
  - `geom-brep/src/curve_face/spline_face.rs` 7;
  - `carrier_net.rs`, `edge_nurbs.rs` and `topo/src/clearance.rs` 4 each.
- Some are the bracket read itself (the `QuadLane`'s `lift` pointer, `wiring_rows`-pinned), and some read a value that is no stored record's.

**What would close it.** One spelling of the lanes' bracket read: each site reads its record by `read_brackets`, which is opt-in per record. Where a site needs the decoration cap, a ruling says the cap is read, and the named read takes it. No production reader reads `Def` against `Com` (the two-doors unit's measurement), so the cap is expected to go.
