---
id: a-face-that-stores-no-image-of-the-edge-has-its-smooth-join-unread
kind: issue
title: A line or spline edge whose face stores no certified image of it is read at its stations and by the turn bound alone, so a smooth join there is unread
status: open
opened: 2026-12-24
priority: P3
cost: E
---

The whole-edge reader compares a wall with a line or a spline edge along the wall's certified image of it (`net_cover`, `plane_cover` in `crates/geom-brep/src/contact.rs`), since the proof stands on the wall holding the edge within ε at the edge's own parameter. A body can hold a spline face with no stored image of an edge. Then the image is derived (`spline_image`, `crates/topo/src/edge_wedge.rs`; `SideImage::derived`), nothing has certified it, and the reader does not take it.

**What it costs.** A crease is still carried by the turn bound where that reaches. A smooth join has no other means and goes unread, where the reader took a derived image before each wall was compared with the edge. An arc rim is not touched by this: it is read off the walls' own rows, which stand on no certificate.

**Who meets it.** No finished body was found to. With the derived path made to panic, 17 of the 13,933 fast tests of `topo`, `sweep`, `step-import`, `editor-core` and `mesh` reach it (default ε, hosted, 2026-12-24), all in `topo` and `sweep`: bodies built by hand in a fixture, or finished ones whose row or surface the test took away or swapped to see them refused. No document, import or mesh test does. The readers that could are check 4 (`edge_wedge_at`), a loop's joints (`edge_wedge_fold_class`), a restated description and the record of an edge (`edge_wedge_read`), and the blend's battery (`edge_wedge`).

**Done when** such a join is read, by certifying the derived image where it is asked for, or every body that is asked for its class stores the image.
