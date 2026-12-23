---
id: creation-defaults-the-first-sweep-left-fixed
kind: issue
title: shell, tube, loft and traced-profile creations still insert fixed sizes rather than sizes scaled to what is there
status: closed
opened: 2026-12-10
priority: P2
cost: E
branch: ux/number-fields
closed: 2026-12-23
pr: 9997
---


## Finding

`creation-defaults-the-author-would-not-keep` (Ev's rule: a default
is the smallest sensible value, scaled to what is already there) was
fixed for the sites it names: the path loop, a new path step, the
rectangle and circle loops, the extrude depth and the blend size. A
sweep of `crates/viewer/src` for creation-time constants found these
still fixed, each reading something it could be scaled to:

- **Shell** — `shelltool::default_thickness` writes a 1 mm wall
  whatever the body; the blend's own measure
  (`session::shortest_edge`, a quarter of the body's shortest edge)
  would serve it.
- **Tubes** — `pane::create`'s `DEFAULT_TUBE_MAJOR_RADIUS` (20 mm),
  `DEFAULT_TUBE_MINOR_RADIUS` (5 mm), `DEFAULT_TUBE_WALL` (1 mm). A
  tube reads nothing, so "what is there" is the scene (or
  `sketch::NOTHING_DRAWN` in an empty one).
- **Loft** — `combine::LOFT_SECTION_STEP` slides each later section a
  fixed step along the first's z, not one scaled to the sections.
- **Traced profile** — `drafts::traced_template` writes a 10 mm leg
  along the trace (`a-profile-on-a-face-is-hard-to-start` is the
  row on starting such a profile; this is only its size).

The revolve's default axis is its own design fork and not this row's.

## Closed (2026-12-23)

PR 9997. The shell's wall is a tenth of the body's shortest edge. A tube, a
loft's step and a traced leg are each a quarter of what is there, and 10 mm
where nothing is drawn.
