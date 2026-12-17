---
id: a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving
kind: issue
title: At a plane face's corner where a line runs on tangent into an arc, both faces are presented and no separator parts them: one f64 and eight Interval pairs (once: leaves_line read no leaving there)
status: closed
opened: 2026-11-21
priority: P0
cost: M
closed: 2026-12-02
pr: 8036
branch: embedcorner/tangent-pair
---


## Finding

Found by EMBED's lane `embed/trace-cylinder` (2026-11-21), tracing the
cylinder buckets of the per-solid census (`measure/gate/census-c2a0c41f40.json`
on `embed/gate-measure`). **37 tests**, all of the plane/cylinder edge
bucket, all valid bodies refused at their door: the fillet sweeps of a
mixed line-and-arc rim (`band_open_mixed_chain_shapes` 10,
`band_mixed_corner` 5, `band_mixed_corner_reach` 5,
`band_open_mixed_chain` 4, `band_mixed_rim_shared_supports` 4,
`band_closed_mixed_chain` 3, `band_closed_mixed_chain_names` 3,
`band_closed_mixed_chain_shapes` 2, `review_closed_chain_junctions_r1_probes` 1).

The plane face's outline runs along a line and on into an arc tangent
to it (a rounded rectangle, an L plate's rounded corner, a notch's
rounded floor), so the vertex between them is a corner of 180° with the
two edges G1 there. The fillet's cylinder meets the plane across one of
the two. The plane's part of a cell at that vertex is read by the line
corner (`present_line_corner`, `crates/topo/src/injective.rs`), whose
step 1 is `leaves_line` (`:4632`): the arc's chart curve must leave the
line toward the face's side, its height over the line strictly growing
on each piece from the vertex, decided at
`SELF_INTERSECTION_CORNER_DEPARTS` off `rate × width × lever`. At a
tangent joint the rate is zero at the vertex: the piece that holds the
vertex straddles zero however small it is, so it is halved `LEAVES`
(24) times and refused `Local` (`:4716`). Every cell holding the vertex
reads the same, and the pair ends at `Budget(Depth)`, reported as
`Uncertified { arm: Departure }` on the shared edge.

## Evidence

- Cheapest reproducer: `sweep::all band_mixed_corner_reach::the_short_and_close_witnesses_build_at_their_closed_forms`
  (0.32 s); others `sweep::all band_open_mixed_chain_shapes::two_arcs_in_one_run_build`,
  `editor-core::all band_closed_mixed_chain_names::a_rounded_pockets_mouth_filleted_by_name_removes_pappuss_volume`.
- Measured on `embed/trace-cylinder-measure` (`CV_TRACE=1`, the `CVLL`
  row printed at the refusal): in every one of the 37 the refused piece
  is the vertex's own, `t = (0, 1.4629e-9)` (or its mirror at the arc's
  other end, `t_v = π/2`), at depth 24, with `rate` an interval holding
  zero, for example `[-3.25e-10, -3.1e-17]` or `[-8.7e-17, 1.72e-10]`,
  and `rise` likewise. The partner cylinder is presented (`Of(Side)`)
  throughout.
- Checked: the straddle at the vertex piece is the printed value in all
  37; the G1 joint is the fixtures' construction (line then tangent
  arc), read off the tests, not measured separately.

## Valid or in band

Valid. A tangent line-to-arc outline is the ordinary rounded profile;
the fillet rows build these bodies as their result.

## What a fix needs

At a vertex where the arc continues the line tangentially, the arc's
departure from the line is second order: its height is `κ·s²/2` off the
line, so a reading of the height itself (its sign off the vertex,
decided on the closed form of the circle in the line's frame), or of
the rate's sign on the open piece with the vertex's zero taken from the
joint's tangency, in place of a rate that must be strictly signed on
the closed piece. `leaves_line`, cost M. The same straight-angle joint
on a curved chart (`present_line_corner` over a cylinder's ruling and a
tangent curve) is likely the same reading; not measured here.

## Read: the line and the arc as one run (EMBED, lane embed/tangent-corner, 2026-11-22)

PR 7320. Where `present_plane_corner` does not decide the conic onto
the line's face side (`leaves_line` refusing), the corner is read by
the conic with the line as its next edge, one run through the vertex
(`present_corner`, "One run through the vertex"; `Corner::run`): the
same reading as from the arc's side
(`a-line-tangent-to-an-arc-at-their-vertex-is-read-by-no-corner-presentation`,
which has the argument and the measurements). `leaves_line` itself is
unchanged: no height or second-order rate is read.

**Measured** (main `4d3402ecb1` with the gate; the 42 tests of the
plane × cylinder edge bucket in this row's nine modules, which hold
its 37; the row names modules and counts, not tests): 0 pass before,
22 after. Of the 20 that do not: 7 refuse at `f64` plane × cylinder
across a line, every one an outline built off the axes
(`work/pcert/a-cylinder-rim-on-a-turned-frame-stores-a-rounding-in-its-axial-channel-at-f64.md`,
untraced here); 1 at `f64` plane × torus across an arc; 5 at `f64`
elsewhere (the depth or pair budget, a vertex alone); 7 at `Interval`.
None of the 20 is traced to its exit.

**On PR 7320's frozen head `bdd319229`** (2026-11-23, after the curved
next edge's reading was removed): 21 of the 42 pass.
`band_open_mixed_chain_shapes::a_compound_corner_of_two_arcs_builds`
passed with it and now refuses plane × torus across an arc at `f64`
(`work/embed/a-corner-of-two-curves-is-read-as-no-run.md`); nothing
else of the 42 moved.

**Not read:** the same joint on a curved chart (`present_line_corner`,
a cylinder's ruling and a curve tangent to it).


## Re-measured (2026-12-02): the row's cause is gone; ten pairs both presented and unparted remain

Through the census door, the row's 42 plane × cylinder tests, on main
`cff2be1fe6` (`embedcorner/remeasure-main`, `measure/remeasure-main.md`)
and on EMBED's stuck-typing head `e8d3e2cd5f`
(`embedcorner/remeasure-stuck`, `measure/remeasure-stuck.md`). Every test
passes; the door's verdicts:

- **32 of 42 hold on main, 31 on stuck-typing's tree.** `leaves_line`
  refusing at the tangent vertex is the exit of none: the plane is never
  `Local` there.
- **One is the corner of two curves** (`a_compound_corner_of_two_arcs_builds`):
  `a-corner-of-two-curves-is-read-as-no-run`'s exit, in flight there.
- **One at `f64`**: `every_edge_of_a_rounded_pocket…` (`editor-core`),
  the plane presented by the one-run reading (`Of(Curve(run))`), the
  cylinder by its side (`Of(Side)`), at the vertex, depth 40, and no
  separator parts them.
- **Eight on main (nine on stuck-typing's tree) only at `Interval`**, all
  with both faces presented and unparted at depth 37–40, in three
  shapes: at the vertex with the plane read as the run; at the vertex
  with the plane read as two corner pieces (`Pair`); along the line edge
  with both faces `Of(Side)`. Three also have a `Budget(Pairs)` exit and
  two the distance walk's `Budget(Depth)`.

What is left of the row is therefore no longer a missing reading but a
pair of presented parts that no separator signs: the planes that part
two wedges (`planes_through`) and the graph separator, at a tangent
line-and-arc joint. Untraced past the refusing pair.

## Closed (EMBEDCORNER, lane embedcorner/tangent-pair, 2026-12-02)

Re-measured on `embed/stuck-typing` (EMBEDCORNER's `remeasure-stuck`):
no exit is `leaves_line`'s any more; at a tangent line-and-arc joint
of a plane face, against the fillet's cylinder, both faces are
presented and no separator parts them, one witness at `f64` and nine
at `Interval`. Traced on `embedcorner/tangent-pair-measure` (each
separator's signs per piece pair at the refusal), the ten split three
ways.

- **The heading** (six `Interval` witnesses: the L plate, two arcs in
  one run, the rounded plate at Pappus, both lattice-drawn outlines,
  the outline through a disc). The cylinder's part of the depth-40
  cell is a strip `6e-13` of a turn wide along the shared line, and
  `heading` read its direction off the chord from the shared vertex
  to the strip's middle: along the line to rounding, its part across
  the line `5e-11` of it and on the plane's side. The bisector of the
  two headings was then no plane (`planes_through` offered nothing),
  in every cell at the vertex, at every depth. `heading` now reads a
  zero side's direction off the chart's derivative across it, as
  `sign_on` reads the face leaving the separator. With exact headings
  the bisector's `a − b` lost its bisecting part below a dihedral of
  `1.5e-8` (the fold of
  `a_crease_under_the_carrier_and_under_the_bisecting_plane_decides_alike`);
  it reads `t × (a + b)` there.
- **The graph's run** (the `f64` witness, editor-core's
  `every_edge_of_a_rounded_pocket_fillets_at_its_closed_form`). The top
  is read as one run through the vertex, the line shared and run on
  along the arc; the cell lies on the line's side and holds the arc only
  at the vertex (`edge_piece`'s reach, `2.3e-8` of a turn). `graph_run`
  held the arc's advance along `t` over that reach against the band
  as a length (`9.4e-9` m), so the graph separator was never offered.
  It now reads the advance for its sign, as `departing` reads a face's
  own side.
- **The extent's sliver** (three `Interval` witnesses: turned and
  moved rounded rectangles chamfered, the short-and-close witnesses,
  the turned L plate): a cylinder's cell just past its seam line keeps
  a sliver of its extent with no zero. Re-homed:
  `a-cell-just-past-a-curved-faces-line-keeps-a-sliver-of-its-extent-with-no-zero`
  (EMBEDCHART's ground).

Measured through the census door, before → after (door asks, embedded
/ refused): the rounded pocket `f64` 9/2 → 11/0; L plate `Interval`
6/2 → 8/0; two arcs `Interval` 2/2 → 4/0; rounded plate at Pappus 4/4
→ 8/0; lattice pocket's mouth 12/2 → 14/0; lattice rounded plate 4/4
→ 8/0; outline through a disc 4/4 → 8/0. Unmoved: the three on the
sliver row, and `wedge_end_doors::a_plane_tangent_to_a_hole_answers_every_op`
(the rider, a tangency at a vertex alone, traced into its own row).
