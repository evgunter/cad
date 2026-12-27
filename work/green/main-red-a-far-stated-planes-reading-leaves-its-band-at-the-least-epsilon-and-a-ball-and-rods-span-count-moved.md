---
id: main-red-a-far-stated-planes-reading-leaves-its-band-at-the-least-epsilon-and-a-ball-and-rods-span-count-moved
kind: issue
title: Main red: two rows of sweep that no row names, one in the fast set at the least epsilon and one slow
status: open
opened: 2026-12-27
priority: P2
cost: M
---


Both were run on main at 98c98663b5a (2026-12-27) with one change to where `topo` asks whether a
corner's cut is in doubt, and again with that change switched off. They fail alike. A clean main was
not built, and neither the cause nor the commit of either was looked for.

- **Fast set, ε least:**
  `a_vertex_on_a_grazing_plane::a_far_stated_planes_in_band_reading_refuses_on_its_section`
  (`crates/sweep/tests/a_vertex_on_a_grazing_plane.rs:529`). Its fixture wants a stored reading in the
  band's gap, and reads -8.82e-13 against a zero of 1.37e-12 (ψ 3e-5, l 1). It passed in a hosted run at
  the least ε on a tree of main from about 21:20Z on 2026-12-26 (52011643432).
- **Slow set, ε default:**
  `a_ball_and_rod_boolean_reads_what_its_doors_keep::the_unit_ball_and_the_rod_read_what_their_doors_keep`
  (`crates/sweep/tests/a_ball_and_rod_boolean_reads_what_its_doors_keep.rs:120`), "certified: SpanCuts
  { spans: 3984, again: 1992 }".
