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

Weighed by three designers in four rounds, and converged. The decision document is the `[ev]` PR's body.

**The clause** (`crates/sweep/README.md`, the loft paragraph).
- A loop with no written cut is a whole circle: one full-turn segment, once PR 7454 lands.
- Lofted against a loop with vertices, it is cut at the points facing those vertices, then pairs segment for segment. Each facing point is the vertex's nearest point on the circle, which is its direction from the centre in the circle's plane.
- It refuses, decided under the band, where the facing points do not go round the circle once and in order, or where a vertex faces the centre.
- Two loops with vertices pair by index from their written starts (PR 3102), and by run once `work/lathe/loft-corresponds-sections-by-segment-not-by-run.md` lands.
- The clause is kernel work, ahead of the shape check (`validate_loft` / `loft_profiles`). It waits on `work/profile/circle-lowers-to-one-segment.md` (PR 7454): until then `circle` and `circle_split(2)` are the same two arcs.

**What refuses.** Each refusal is one G6 value in the pane's words: sections named as the pane names them, never "segments", and a circle said as a circle.
- **Different vertex counts** (pentagon to square).
  - Stated as a limitation: the loft takes no match points (connectors) yet.
  - It offers no lever: once by-run lands a station on a side is no lever.
- **A whole circle between two sections with vertices**, in this version.
  - The lever is a lead that opens the circle as `circle_split`. n is filled with the neighbours' shared corner count, and n ≥ 2, since `circle_split(1, φ)` reads as seamless after PR 7454.
  - The angle facing the first neighbour's start corner is given with it. A would fill the field with it; B and C would state it beside the field. This is G6 wording, picked at the build.
  - The account says that equal arcs face every corner only for a square or a regular polygon, so a non-square rectangle shears, and that an extrude of that profile gains walls.
  - With different counts on the two sides there is no lever: that case is the vertex-count limitation.
  - Lofting in two parts and unioning is not named in the refusal. It builds on some sizes and refuses where the walls are tangent at the shared circle, as they are on the drive's default sizes (A, round 4). The relay row carries it as a case to drive.
- **"Recourse: supply sections with the same shape" is retired** in the same unit as the refusal rewrite, which can land now. Followed literally, it builds a body twisted 135°.

**Rejected.**
- **Equal shares by run for every loop.** This was A's first report, and C's for unequal counts. It shears the circle, the one case that can be checked, and it picks information no section holds.
- **The viewer re-authoring the circle as `circle_split(4, φ)` as the fix.** That writes the loft's correspondence into a profile that extrude and naming also read, and equal arcs cannot face a non-square rectangle.
- **Relaying the facing points through a circle between two cornered sections.** This was B's and C's first reports. The points arrive from two placements, so the union is either undecidable at an enclosure scalar or mints hairline and sliver walls. It needs a coincidence decision, filed as its own row.
- **Narrowing LATHE's by-run row to keep a written station as a match point.** The skin cannot tell a written station from a fillet's run-in: `Join`, `ValidatedLoop` and `DecidedJoint` record no maker, and both are constructed joints. Telling them apart would read intent from spelling.

**For LATHE's row (a note for Ev, not a change).** Pairing by run removes the one workaround that builds 5-to-4 today, a station on a side. That case then waits on connectors.

**Build notes.**
- `loft_geometry`'s doc in `skin.rs` ("The correspondence is the author's") gains the clause. The `SectionShapeMismatch` doc and display carry the refusal rewrite.
- `check_shapes` labels a vertex count "segments" and always uses section 0 as the reference. `section_slab` reports a pole-count disagreement, which compatible strips rule out, as the user's `SectionShapeMismatch { section: 1 }`. Both are filed or appended by the side-rows lane.
- Each strut is a crease at the corner that fades to tangent at the circle. Whether every reader of an edge's angle copes with a wedge that reaches 180° at an endpoint only is unchecked.
- The relay row, filed as `work/carverest/a-circle-between-two-cornered-sections-takes-cuts-from-both.md` (on `ux/orchestrator`): a whole circle between two sections with vertices, with its coincidence decision under the band and the `pin_strips` pattern as the route.
