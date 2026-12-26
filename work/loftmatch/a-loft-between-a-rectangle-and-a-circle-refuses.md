---
id: a-loft-between-a-rectangle-and-a-circle-refuses
kind: issue
title: the first loft a person tries, a rectangle to a circle, refuses: sections must have the same number of segments, said as 'section 1 has 2 segments and section 0 has 4'
status: closed
opened: 2026-12-13
closed: 2026-12-24
priority: P0
cost: H
refs: [a-wrapped-loft-needs-walls-whose-rim-is-one-point, the-loft-tool-has-no-row-for-the-match]
pr: 10667
branch: loftmatch/match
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

The kernel half (`crates/sweep/src/skin.rs`) is LOFTMATCH/INLANE/LATHE ground.

## Design (PR 9154)

Weighed by three designers, in rounds after each of Ev's two answers.
They agree, and Ev approved it on 2026-12-22. The rule is the sweep README's paragraph on a loft's
correspondence, and the decision document is the PR's body. Ev asked
(2026-12-14) for the build to leave the UX program, so the row moved
here.

**This row's build:** the match as a required field on the loft node, in
the kernel, the file, the Python door and the façade, with `in_order`
and `struts`. `wrap` is
`a-wrapped-loft-needs-walls-whose-rim-is-one-point`, and the viewer's
row is `the-loft-tool-has-no-row-for-the-match`.

**Rejected.**
- Anything implicit, the circle included. An earlier design landed a
  strut on a whole circle by rule. "A loop with no corners" is a class
  of spelling and not of shape: a rounded rectangle is as smooth as a
  circle and has eight written joints.
- `facing(section)`: each vertex of a named section to the nearest point
  of the others. Rectangle to circle comes out as twisted walls. A
  20 × 10 to a 20 × 11 rectangle builds from one source and refuses from
  the other. On a concave outline, or as a section slides, the landing
  points jump without a refusal.
- A cut at the direction from a centre. Only a circle has a centre
  somebody wrote.
- Storing struts expanded as points. A resized rectangle would keep
  stale cuts.
- A match per section or per loop. Struts span every section.
- Equal shares by length. No case needs it. It can be added later
  without moving a body.

**Build notes.**
- **Naming is the largest open cost** (`names/role.rs`).
  `LoftSeam(Vec<(SectionId, ProfileVertexRef)>)` fits a strut whose ends
  are vertices. A side-and-fraction end needs a role, as `SubArc` has.
- Not traced: whether `pin_strips` or the sub-arc path takes a cut at an
  arbitrary fraction of a segment, and whether a station survives in
  `ValidatedLoop` once
  `work/lathe/loft-corresponds-sections-by-segment-not-by-run.md` lands.
  That row goes ahead as written: a vertex is a run boundary.
- `in_order` on a whole circle refuses, since a circle has no written
  start to count from. Two circles are `wrap`.
- `check_shapes` goes, with `SectionShapeMismatch { what: "segments" }`,
  which has no producer left.
- The node's new field needs an edit arm, or `SetLoftSections` widened.
  The Boolean op kind is the precedent to read.
- Until PR 7454 lands (`work/profile/circle-lowers-to-one-segment.md`) a
  `circle` is two arcs. `wrap` does not care: the joints between them are
  not corners. `in_order` counts two vertices there.

- 2026-12-23 — Banded P0 on request in chat, as an everyday part that does not
  build. Measured on main `312541cf0e` from Python: a square lofted to a
  circle refuses "a loft joins its sections vertex by vertex …" and says
  to write the circle as a split circle of 4 arcs; written that way it
  builds. So there is a way through today, and what this row owes is the
  loft as a person first writes it.

- 2026-12-24 — Built on `loftmatch/match`. The notes above, traced:
  - The sub-arc path and `pin_strips` take a cut at any fraction. The cut
    is made before the skin (`cut_sections`, `crates/sweep/src/strut.rs`),
    so what they read is a line or an arc like any other.
  - A strut's end within a side has a name, `AtStrut` or `PastStrut` by the
    strut's minted id. An end at a vertex keeps the name it had.
  - A vertex is every vertex of the validated loop, a station among them,
    until `loft-corresponds-sections-by-segment-not-by-run` lands.
  - A `circle` is still two arcs, so both joints between them need struts:
    a rectangle to it without a twist takes six. After
    `circle-lowers-to-one-segment` the second joint is gone, and a saved
    match with an end at it refuses, naming it.

## Closed

2026-12-24, by PR 10667: a rectangle lofts to a circle with six struts, from
the kernel, a document and Python. What is left of the design is
`a-wrapped-loft-needs-walls-whose-rim-is-one-point` (`wrap`, which needs none
written) and `the-loft-tool-has-no-row-for-the-match` (the viewer, where this
loft cannot be drawn until then).
