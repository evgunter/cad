---
id: a-loft-between-a-rectangle-and-a-circle-refuses
kind: issue
title: the first loft a person tries, a rectangle to a circle, refuses: sections must have the same number of segments, said as 'section 1 has 2 segments and section 0 has 4'
status: open
opened: 2026-12-13
priority: P1
cost: H
design: true
---


## Finding

Driven (exploratory drive 2, `ux/drive-2`, 1400 × 900):

```text
click "Add feature"
click "New profile"
click "Add rectangle loop"
click "New profile"
click "Add circle loop"
click "Loft tool…"
clickat 1160 140        # Profile 1 in the graph strip
clickat 1330 140        # Profile 2 in the graph strip
click "Commit loft"
```

The toolbar turns to `failed: "Loft 1"`; Properties reads

> "Loft 1" failed: the skin construction refused: section 1 has 2
> segments and section 0 has 4, but sections are matched by index.
> Recourse: supply sections with the same shape

(`crates/sweep/src/skin.rs:544`). The viewport shows the two outlines
lying on each other in one plane, and nothing else.

What a person meets:

- **Square-to-round is the loft everyone tries first**, and it cannot
  be made. "Supply sections with the same shape" asks for the one
  loft that is just an extrude: two rectangles do loft (a 10 mm cube
  from the default sizes), so the tool works only where it is not
  needed.
- **The sections are numbered twice, differently.** The refusal says
  "section 0" and "section 1"; the loft's reads rows in the same pane
  say `section 1: "Profile 1"` and `section 2: "Profile 2"`, and its
  value row is `section 2 station slide 1`. "Segments" (a circle is
  two arcs) is the kernel's word for a count the author never wrote.
- The selected profile is not seeded into the tool: it opens on
  `none picked` with Profile 2 selected (the Boolean tool's twin is in
  `extrude-on-a-face-makes-a-separate-body`).

## Design question

Whether the loft matches sections of unequal piece counts itself
(splitting pieces of the poorer section so the counts agree, which is
kernel work in `crates/sweep` and not this program's ground), or the
viewer offers that split as the refusal's recourse; until then the
refusal names the sections as the pane does and says it in the
author's words ("Profile 2 is a circle, 2 pieces; Profile 1 has 4:
a loft needs the same number"). `the-pattern-tool-asks-nothing` and
`creation-defaults-the-first-sweep-left-fixed` cover the loft's
fixed 10 mm section step.

The kernel half (`crates/sweep/src/skin.rs`) is CARVEREST/INLANE/LATHE ground.
