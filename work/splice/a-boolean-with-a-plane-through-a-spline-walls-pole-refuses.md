---
id: a-boolean-with-a-plane-through-a-spline-walls-pole-refuses
kind: issue
title: A Boolean whose plane face runs through a spline wall's pole refuses, where the split cuts
status: open
opened: 2026-12-29
priority: P2
cost: M
---

`topo::split` cuts an egg by a plane that holds its axis, and its section is
the wall's own meridians (`pair_section/spline_implicit/pole_lines.rs`). A
Boolean with a solid whose face is in that plane refuses, by
`boolean::section_table::clear_of_poles`: `GermSectionUnbuilt`, "only a split
reads the section from there yet". It refused before the split was taught it
too, by the corner's missing normal.

**What stands behind that line**, measured with it taken out, on
`splice/pole-split`, release, ε 1e-9, an egg a metre or two tall and a brick
whose one face holds the axis:

- **An egg on two half walls**, cut along its edges, refuses
  `JoinDesync("a site lies on two components of its section")` in every op. Two
  lines of one wall end at the pole, and `CarriedSection::site` reads a site by
  its place alone. The splitter asks `CarriedSection::site_leaving`, which
  tells them apart by the direction the germ leaves in. `join::germ_branch`,
  `join`'s seats and `join::carried_foot` hold a germ, and would ask it too.
- **An egg on four walls**, cut along its edges, does not end inside nine
  minutes. A sample of the stack is in `boolean::shell_witness`
  (`stands::ladder` over `solid_contain::holds_on_boundary`), where each point
  asked of a wall re-reads the wall's speeds through `Trim::arms_over`.

**Done when** the four ops of an egg and a brick with a face through its axis
hold their closed forms, on two walls and on four, along the edges and between
them.
