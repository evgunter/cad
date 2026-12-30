---
id: the-axial-offset-door-reads-a-cone-and-a-caps-section-once-for-each-edge
kind: issue
title: The axial offset door reads what a moved cone and a moved cap meet in once for each edge, not once for the pair
status: closed
branch: honeone/offset-section-once
opened: 2026-12-29
priority: P2
cost: E
closed: 2026-12-29
---

Found by reading, in the re-cut of
`surface-pair-sections-are-classified-by-tables-beside-route`.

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

## 2026-12-29: done

`offset_charts_together_staged` reads each cone and cap once, over the hull of
the old edges' covers, and holds the answer by pair (`offset_derive::PairSections`).

**The pose.** A frustum of `tan α = 1/50` over `y ∈ [5, 20]`, its apex at the
origin, with a flat at `x = 0.08` that a notch breaks in two. The wall moves in
until its apex stands `20·ε` short of the near end, and the flat to `±0.8·ε`
off the axis. Read edge by edge, the near two took the hyperbola and the far two
the rulings, and the body finished. It is
`two_edges_at_different_reaches_of_the_apex_take_one_section`
(`crates/sweep/tests/an_axial_offset_reads_a_cone_and_a_cap_once.rs`), red
before the change at ε = 1e-9, 1e-6 and 1.37e-12.

Only the edge stage takes the held section. The corner stage solves the
corners on the charts' constraints and reads no section.

**Some poses newly refuse, and some newly build.** The reading
(`pair_bound`, `crates/geom-brep/src/intersect.rs`) is a sum. One part grows as
the region nears the apex, and the other is a rounding that grows with its
farthest reach. The pair's region has the first from its near edge and the
second from its far one, so its sum can pass ε where each edge alone reads under
it. Where the two parts are far apart in size, one edge decides the pair.

- **Newly refuses** at ε = 1.37e-12: a frustum of `tan α = 1` over
  `y ∈ [0.5, 20.5]`, its flat to `0.8·ε` and its apex `3·ε` short of the near
  end. It took four rulings before. It is
  `a_pair_whose_reading_is_in_band_refuses_where_each_edge_reads_alone`.
- **Newly refuses** at ε = 1e-9: the same cone over `y ∈ [0.5, 20]` with its
  apex `2.5004·ε` short, a window about 0.1% wide.
- **Newly builds** at ε = 1.37e-12: a frustum of `tan α = 1/50` over
  `y ∈ [5, 100]`, whose far edges alone read in the band and whose near ones
  take the hyperbola. It is
  `a_pair_that_its_near_edges_decide_takes_the_hyperbola`.

On 432 poses of six such frustums, 9 newly refuse at ε = 1.37e-12, all four
rulings before, and 7 newly build. At 1e-9 and at 1e-6 none does either, and the
62 that built with two choices build with one.

**What is left** is a plane that is two records:
`a-pair-is-held-by-surface-record-and-a-split-gives-one-plane-a-record-for-each-piece`.
