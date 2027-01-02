---
id: import-chooses-a-pairs-section-once-for-each-printed-edge
kind: issue
title: STEP import chooses what two surfaces meet in once for each printed edge, not once for the pair
status: open
opened: 2026-12-29
priority: P3
cost: M
---

Found by HONEONE by reading, in the re-cut of
`surface-pair-sections-are-classified-by-tables-beside-route`. No file was
imported.

`[one-way.region]` (`docs/DESIGN.md`) has the curve that stands for a section
chosen once for a pair in an operation. Import
(`crates/step-import/src/build.rs`) reads it for each printed edge, through
`read_section` and `topo::section_near`, over that edge's own region. Where a
plane is nearly parallel to a cylinder's or a cone's rulings, or passes near a
cone's apex, a short edge can take a line and a long one on the same pair the
conic. It also asks `plane_cone_section` a second time for an open conic, over
the same region and at the same band, because the verdict that says so
(`SectionVerdict::OpenConic`) hands no curve. Those two agree, and the second
is only repeated work.

**What to build.** The pair's choice, held for the file's two surface records
over the hull of the regions of the edges between them, each edge taking its
part. The offset doors' slot for a pair is the pattern
(`crates/topo/src/offset_derive.rs`, `PairSections`).

P3: each edge's curve is measured against the curve printed for it, so either
choice is within the file's own accuracy, and no file was seen to part.

**Done** when two edges on one pair of a file's surfaces take one choice.
