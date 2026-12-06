---
id: a-joined-meetings-section-at-its-end-is-unpinned-against-its-roots
kind: issue
title: The co-surface reading takes a joined meeting's section at the span end's point, not its root's; no row tells the two apart, and they differ only at a section's branch point
status: open
opened: 2026-12-02
---


## Finding

Filed by GERM's lane `germ/u4d-spline-arms` (PR 8019), at review (R2's
mutant M12 survives).

`CoReading::meet` (`crates/geom-brep/src/curve_pair/on_surface.rs:1339`)
reads a joined meeting (`OnSpan::Joined`) at the read span's end point
(`ends`, `on_surface.rs:1304`). That point is used for its section, for
its `LegOverEdge` placement, and for the landing point `CoMeeting`
carries. Every other meeting is read at its place, through
`Place::decide`. This is needed: a landing at the root's point is the
wrong vertex
(`sphere_region_spline_rows::a_crossing_joined_to_the_vertex_by_a_shallow_run_is_the_vertexs`
goes red without it).

M12 reads the section at the root's point instead of the end's, and no
row goes red. The run holds the end and the root within the band of the
surface. So the two points read different sections only where a
section's sign changes inside that band about the run. That is at a
section's branch point: a cone's apex, a torus's top or bottom circle,
or a Villarceau crossing. The direction table already reads a meridian
against a near-crest parallel `LegOverEdge`.

**Checked:** that the rows in `on_surface`'s and the sphere region's
suites pass either way, by mutant. **Not checked:** a joined run ending
at a branch point.

**What it needs:** a row with a joined end within the band of a cone
apex or a torus crest, where the end's section and the root's differ,
so that the end's reading is pinned.
