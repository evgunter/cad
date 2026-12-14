---
id: a-loft-between-a-rectangle-and-a-circle-refuses
kind: issue
title: the first loft a person tries, a rectangle to a circle, refuses: sections must have the same number of segments, said as 'section 1 has 2 segments and section 0 has 4'
status: open
opened: 2026-12-13
priority: P1
cost: H
design: true
branch: ux/ev-loft-circle
pr: 9154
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

## Design (PR 9154)

Weighed first by three designers in four rounds. Ev's first answer
(2026-12-14) was against the circle clause as a special case beside the
refusal of unequal counts. His idea: several explicit ways to state
correspondence, and the implicit pairing dropped. The same three were
re-dispatched with his comment and converged in three more rounds. The
decision document is the `[ev]` PR's body. The rule is the sweep
README's loft paragraph.

**The design.**
- The loft carries a required **match**, one per loft, with no default
  in the kernel or Python. It is stored as the rule.
- The skin takes **struts**: seams naming the point each passes through
  on each section. One wall runs between consecutive struts.
- Two forms ship: `in_order` (Ev's PR 3102 ruling, by run) and `struts`
  (the author's list, which is what "connectors" was).
- A strut **lands** where it names no point only on a whole circle, at
  the direction from its centre in its placed plane. On a loop with
  corners every end is written: a corner, a station, or a side plus a
  fraction along it by arc length.
- The viewer's Loft tool gets a Match row, filled with `in_order` where
  it builds and left empty otherwise. For `struts` the author picks one
  point per section, and the struts are drawn in the preview.
- Refusals are each one G6 value in the pane's words, never "segments".
  "Supply sections with the same shape" is retired. The refusal rewrite
  can land ahead of the rest.
- It waits on PR 7454 (`work/profile/circle-lowers-to-one-segment.md`):
  until then `circle` is two arcs with corners, and `in_order` refuses
  4 against 2.

**Rejected or later.**
- The circle clause as an automatic rule, with unequal counts refused
  and no lever (PR 9154's first design): Ev's first answer.
- `facing`, every corner of every section landing on the others, as a
  first-version way. It needs a centre nobody wrote for a loop with
  corners, and a coincidence decision; near-equal rectangles sliver
  (20 × 10 to 20 × 11 faces at 26.6° and 28.8°). It is a later
  additive way and carries
  `work/carverest/a-circle-between-two-cornered-sections-takes-cuts-from-both.md`'s
  coincidence decision.
- A derived landing on a loop with corners: by nearest point, or by a
  ray from the centroid. Nearest point piles onto corners, jumps
  silently on concave loops, and slides with an edit to the other
  section until the loft refuses. A centroid is a centre nobody wrote.
  The author is already writing the strut, so the end costs one pick.
- Storing struts expanded as points. That freezes them, so a resized
  rectangle would keep stale cuts. The rule is stored instead.
- A match per section or per loop. Struts span every section, and one
  loft-wide `in_order` covers a square with a round hole lofted to a
  square with a hexagon hole.
- Equal shares by length, as a way now. No case needs it; it is a
  later addition.

**For LATHE's by-run row.** It goes ahead as written. A station counts
for nothing by itself, but a strut may name one. 5-to-4 builds under
`struts` with a point on a side, so nothing waits on connectors.

**Build notes.**
- **Naming is the largest open cost**, and EMIT should rule on it
  first (`names/role.rs`).
  - `LoftSeam(Vec<(SectionId, ProfileVertexRef)>)` already fits a
    strut.
  - `LoftWall` needs a rule for a landed section.
  - A landed cut and a side-fraction end need roles, as `SubArc` has.
  - Uniqueness is unproven. Try a one-vertex loop.
- Not traced: whether `pin_strips` or the sub-arc path takes a cut at
  an arbitrary fraction of a segment, and whether a station survives
  in `ValidatedLoop` once by-run lands.
- The landing point for v-degree 2 or more, and for several unnamed
  sections in a row: which named ends it faces is a build decision.
  The current means is the chord between the strut's adjacent named
  ends.
- `check_shapes` (it labels a vertex count "segments" and always uses
  section 0 as the reference) goes with the check. `SectionShapeMismatch
  { what: "segments" }` has no producer left.
- `loft_geometry`'s doc in `skin.rs` ("The correspondence is the
  author's") becomes literal. The node's new field needs an edit arm,
  or `SetLoftSections` widened; the Boolean op kind is the precedent to
  read.
- Each strut is a crease at the corner that fades to tangent at the
  circle. Whether every reader of an edge's angle copes with a wedge
  that reaches 180° at an endpoint only is unchecked.
