---
id: a-row-halved-by-differences-widens-its-coefficients
kind: issue
title: A spline row halved by differences doubles its coefficients' widths at every level
status: open
priority: P3
cost: E
opened: 2026-12-24
---

Found by `embedsmooth/wide-touch`, which fixed the contact reader's.

De Casteljau's step at the half can be spelled `a + (b - a) / 2` or `(a + b) / 2`. At an enclosure scalar the first counts `a` twice, so two equal widths come out doubled, at every level: a form of degree `n` leaves a halving up to `2ⁿ` times as wide. The second averages the widths. In the contact reader one halving took a degree-10 sine's middle coefficient to a width of 270, its widest having been 1.5, so halving a piece could not narrow it. Spelled the second way (`Bern::halves`, `crates/geom-brep/src/contact.rs`), the row's inexact fixture over ±2e-5 fell from 30 s and 1.0 GB to 11 s and 0.36 GB.

**Still spelled the first way:** `row_parity`, `crates/geom-brep/src/curve_face/line_patch.rs`.

The cell split in `crates/geom-brep/src/pcurve_cache/spline_incidence.rs` steps by `homogeneous_step` (`crates/geom-core/src/interval.rs`), which reads the number tight at any fraction. Its expression at `Sym` is the difference still, whose first-order remainder doubles the same way, so the average is the better one at the half.

`Bern::split_at` keeps the first spelling away from the half, where its fraction is itself an enclosure.

Closes when it is averaged, or says at its site why not.
