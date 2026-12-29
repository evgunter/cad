---
id: the-axial-offset-door-reads-a-cone-and-a-caps-section-once-for-each-edge
kind: issue
title: The axial offset door reads what a moved cone and a moved cap meet in once for each edge, not once for the pair
status: dispatched
branch: honeone/offset-section-once
opened: 2026-12-29
priority: P2
cost: E
---

Found by reading, in the re-cut of
`surface-pair-sections-are-classified-by-tables-beside-route`. No pose was
built.

**What is wrong.** The axial door (`crates/topo/src/offset_axial.rs`) reads a
moved cone against a moved cap that is parallel to its axis with
`cone_cap_section`, once for each edge, over the old edge's own cover, and
keeps the answers by edge (`cone_sections`). `[one-way.region]` asks for one
choice for the pair. Where the cap ends up within ε of the cone's axis, the
section is a hyperbola, and two rulings stand in for it past some distance
from the apex. That distance is read at the edge's own reach
(`SectionPoseRead::PlaneConeApexPair`). So of two edges on the pair, one near
the apex and one far from it, one can take the hyperbola and the other the
rulings.

**What to build.** One reading for each pair of moved charts, over the hull of
the covers of every edge of the scope between them, held by pair. The corner
stage and the edge stage both take it from there.

- File: `offset_axial.rs` alone.
- Waits on nothing. SHELL's draft PR 12078 changes how that file mints a
  hyperbola's arc, and leaves this loop as it is.
- The hull is read where the edge alone was, so a pose can newly fall in the
  band and refuse. That is what the principle asks. Say in the PR which rows
  move.

P2: it takes a cap that lands within ε of the axis, and a pair with two edges
at different distances from the apex.

**Not worth building:** the same file's `mint_carrier` calls
`plane_sphere_section` and `plane_torus_section` by name, beside the C5 table.
The first reads no region, and the second reads the one region of the whole
scope, so each has one answer in an operation.

**Done** when the door reads each cone and cap once, and a row with two edges
on one pair shows them holding one choice.
