---
id: two-curved-faces-stuck-together-at-a-junction-of-their-section-are-refused-at-the-root-with-no-lens
kind: issue
title: Two curved faces both stuck at a vertex where their section's curves meet are refused at the root (stuck together, no lens), before any split
status: closed
closed: 2026-12-23
pr: 9827
opened: 2026-12-20
priority: P1
cost: M
refs: [a-sphere-against-a-torus-read-by-two-curves-splits-to-the-depth-floor-with-no-separator-margin-undecided]
branch: embed/section-run-through-junction
---


## Finding (2026-12-20, `embed/section-edge-point`, main `820041f762`)

Three of the four unions in
`sweep::all germ_sphere_torus_placements::a_ball_against_a_donut_carries_onto_the_torus_and_builds`,
asked through the gate's question over their one solid (depth 40,
65,536 pairs; scratch probe, f64, ε 1e-9), refuse at depth 0 to 2:

| union | refusal | splits |
|---|---|---|
| spline edge (donut ∪ moved ball) | `Uncertified { 5v7 (Sphere), 6v1 (Torus), Vertex 16v1, Departure }` | 0 |
| ball ∪ donut about (1,1,0) | `Uncertified { 2v3 (Torus), 5v1 (Sphere), Edge 4v3, Departure }` | 2 |
| donut ∪ ball | `Uncertified { 1v5 (Torus), 3v3 (Sphere), Edge 11v1, Departure }` | 1 |

**The site.** It is the same in all three: `injective.rs` `first_order`, the
stuck pair (`stuck_together`, ≈21852) with no lens (`lens` returns
`None`, the refusal after "Against a part unpresented at a vertex …").
The cells are the root windows, whole charts. Both faces are
`Err(Unpresented::Structural)` at the section's vertices:
- spline union: the sphere at `{9v1, 12v1, 16v1}`, the torus at `{16v1}`;
- the other two: both faces at `{6v1, 8v1}`.

These are the vertices where the sphere/torus section's curves meet (the
section is read by two curves). Logged with the scratch probe in
`~/.local/share/cad-work/p1-remeasure/probes-se.patch` (`P1STUCK`).

**What the refusal rests on.** `stuck_together`'s doc calls it a cost
guard that refuses only what exhaustion would, *provided each part's
locus is true*: every cell of the face near it is unpresented against
this partner. Here the loci are each face's `Structural` claim that no
cell holding the junction vertex is presented. Each face's corner there
lies between two section curves that meet at the vertex. If they meet at
a straight angle, which is the expected shape where one smooth section is
cut into two curves (not measured), that is the corner
`[topology.tiers]` "A side" reads from one edge against its curve
continued past the vertex. The curved presentation has no such reading
today (`present_curved_as`/`graph_read`; the ring in the parent row
fails the same way as `Local`, not `Structural`).

**Re-asked after the lap fix (2026-12-20, `embed/section-edge-point`, and
with the graph at the join, `embed/section-edge-graph-at-join`).** The
three unions read the same at depth 0 to 2. They refuse in `first_order`
before any presentation of a cell or any graph is read, so neither change
reaches them. The ring, whose refusal was a different exit, reads
`Embedded` with both.

**Not classified.** Whether the faces' corners at the junction vertices
are straight angles (two section curves meeting with one tangent) is not
measured. The repair depends on it. If they are, the corner is
`[topology.tiers]` "A side"'s straight angle, and the `Structural` loci
are too large where a curved face has no reading of a corner between two
curves. If they are not, what `stuck_together` should conclude without a
lens at such a corner is a question of its own. The next step is
measuring the two curves' tangents at 16v1, 6v1 and 8v1 on each face.

**A measuring lane is out (2026-12-22)** on the open question above: the corners' angles at the junction vertices, on each face. It builds no repair. (EMBED orchestrator)

## Measured (2026-12-22, `embed/stuck-junction-trace`, main `cf43dad81f`)

**The corners are straight angles, and the chart has no reading of
them.** A smaller cell does not help: the claim that no cell holding the
vertex is presented is true at every cell size. A plane, a cylinder and
a cone read such a corner as one run through the vertex. The sphere and
the torus are left out of that reading by its scope. With the scope
lifted in a scratch build, all three refusing pairs read `Embedded`, and
so does the whole solid of donut ∪ ball. The spline body does not: it has
two more obstacles of other kinds.

All of it is f64, ε 1e-9, depth 40, 65,536 pairs, opt-level 1 with
debug assertions, through `clearance::embedded` (the gate's question).

### 1. The three refusals

They read as filed; nothing moved.

| union | refusal | splits | ask |
|---|---|---|---|
| spline edge | `5v7 (Sphere), 6v1 (Torus), Vertex 16v1, Departure` | 0 | 5.9 s |
| ball ∪ donut about (1,1,0) | `2v3 (Torus), 5v1 (Sphere), Edge 4v3, Departure` | 2 | 5.3 s |
| donut ∪ ball | `1v5 (Torus), 3v3 (Sphere), Edge 11v1, Departure` | 1 | 3.9 s |

One correction to the finding above. On the spline union's root cell the
torus is `Local`, not `Structural`: that cell is a whole turn wide, which
fits a refusal by `sheets` (two copies of the face's extent; the exit was
not logged). `unsigned_against` is what types the torus stuck at 16v1,
against the unpresented sphere. In smaller cells there it is
`Structural`. On the other two unions both faces are `Structural` at the
root.

### 2. The angles

Each junction is where the section crosses one face's own seam (the
sphere's at 16v1, at ball ∪ donut's 6v1 and at donut ∪ ball's 8v1; the
torus's at the other two), so one smooth section is cut there into two
edges. At each vertex both edges are shared by the two faces.

*Lean* is `curves_lean`, the sine of the angle between the two chart
tangents times the shorter chord, in metres; the band is 1e-9. *Chart
curvature* is that of the path in `(u, v)`, signed along the first edge,
the same for both edges to the digits shown.

| vertex | face | lean (m) | chart curvature | from the implicit surfaces |
|---|---|---|---|---|
| 16v1 | sphere | 1.5e-14 ± 8e-13 | 1.998939 | 1.998937 |
| 16v1 | torus | 9.9e-15 ± 7e-13 | 0.245344 | 0.245343 |
| 6v1, ball ∪ donut | torus | 1.0e-13 ± 4e-12 | 0.064902 | 0.064901 |
| 6v1, ball ∪ donut | sphere | 6.3e-15 ± 2e-12 | 0.293700 | 0.293701 |
| 8v1, ball ∪ donut | torus | −8.0e-14 ± 3e-12 | −0.294187 | −0.294186 |
| 8v1, ball ∪ donut | sphere | 4.2e-15 ± 4e-12 | 0.335073 | 0.335073 |
| 6v1, donut ∪ ball | torus | −3.5e-13 ± 1.4e-11 | −0.271891 | −0.271892 |
| 6v1, donut ∪ ball | sphere | 2.8e-14 ± 3.1e-11 | −0.056752 | −0.056754 |
| 8v1, donut ∪ ball | torus | −3.8e-14 ± 4e-12 | 0.142460 | 0.142461 |
| 8v1, donut ∪ ball | sphere | −3.9e-15 ± 3e-12 | −0.192446 | −0.192446 |

- **In space.** The two edges' unit tangents are opposed at every vertex.
  The sine between them is at most 6e-13, with an enclosure of at most
  2e-10. Their curvature vectors agree within 2e-8.
- **Independent check.** At each vertex I took `∇F × ∇G` of the sphere's
  and the torus's implicits, and the curvature from their second
  derivatives, in 50-digit arithmetic and with nothing from the section
  code. Each edge's tangent is within 4e-9 of `∇F × ∇G`, and its
  curvature vector within 1.6e-5, of about 2 to 4.5. The faces cross
  there at a sine of 0.65 to 0.85, so the exact section is regular at
  the vertex and has one tangent. The angle is straight, not merely
  small.

So the two edges agree in angle and in curvature: no first- or
second-order reading tells one from the other's continuation.

### 3. Why each face is unpresented

The return is `beside_curve`'s
`Structural(Stuck::Vertices(unread_corners(…)))`. What reaches it:

1. `corner_of` names the corner, `OnShared::Both`.
2. `reading_in`'s both-shared arm asks for two curves the chart reads
   (they are, each a `Form::Row`), not lying back, at an undecided lean.
   All of that holds.
3. The arm then asks (on that main) `runs_through(s) || ruled_run(…)`,
   or `walls_run`:
   a chart with no periodic axis, two conic arcs on a cylinder or a
   cone, or two spiric walls on a torus. **This is the only condition
   that fails.** A section spline on a sphere or a torus is none of them.
4. No quadrant, far-end or pose reading applies (these spheres have no
   poses), so the vertex is unread.

It assumes that a corner no reading takes from the vertex alone is taken
by no reading in any cell holding it. That is a fact of the face, the
vertex and the shared cells there, not of the cell's size.

**The locus is true at every cell size.** In the split walks below, of
the cells whose reach holds one junction vertex and no other, over the
three pairs and both faces, 2,625 are `Structural` and 5 `Vacuous` (off
the face), down to a side of 6e-6 rad on the sphere and 1.2e-5 on the
torus. None is presented. `stuck_together` refuses here only what the
walk would.

### 4. Split instead of refused

A scratch switch returned `Split` where `stuck_together` holds with no
lens. Each question was asked over the refusing pair's two faces alone:

| union | reads | splits | time |
|---|---|---|---|
| spline edge | `Uncertified`, `5v7`, `6v1`, Vertex 16v1, Departure | 858 | 56 s |
| ball ∪ donut | `Uncertified`, `2v3`, `5v1`, Edge 4v3, Departure | 1,672 | 259 s |
| donut ∪ ball | `Uncertified`, `1v5`, `3v3`, Edge 11v1, Departure | 1,515 | 187 s |

Each stops at the depth floor on the same refusal. The last cells
(3e-6 by 1.2e-5 rad on the torus) close on 16v1, 6v1 and 8v1, both faces
`Structural` there. The whole solids were not
walked to the end under this switch: each holds its pair, so none can
certify.

### 5. The repair, as a choice

**The reading that carries over is the run through the vertex.**
`[topology.tiers]` "A side" gives a straight angle two readings:

- *From one edge, at order two* (`bends_onto_face` on a plane). It does
  not carry over. It needs the other edge to bend to the face's side of
  the first one continued, and here the two curvatures are equal. The
  rows also have no form past the vertex.
- *As one curve through the vertex, "where the chart has that
  reading".* `curve_onward` is that reading, and it already takes a row
  that stops at its vertex. A sphere or torus chart lacks only the scope.

**Measured with the scope lifted** (scratch switches in `reading_in` and
in `graph_read`'s `runs_on`; every other check still asked), over the
refusing pair's two faces:

| union | reads | splits | time |
|---|---|---|---|
| spline edge | `Embedded` | 200 | 39 s |
| ball ∪ donut | `Embedded` | 817 | 258 s |
| donut ∪ ball | `Embedded` | 592 | 165 s |

**What the scope stands for.** `apart` reads three copies of a run, which
rests on each run of the other edge reaching less than a turn on either
axis. A conic or a wall image has that by kind; a section spline does
not. On these edges it holds: traced along the exact section, the
longest reaches 0.94 of a turn in the sphere's `u`, and the rest less.
It could be read off each edge's own row instead of its kind. That
premise, and the sphere's poles (`chart_regular`), are what a unit has to
argue. The switch argues neither, so its `Embedded` shows that the
separators suffice, not that the reading is sound.

**Two scopes, not one.** The spline pair needs the *one-shared* straight
angle as well. At 9v1 and 12v1 the section crosses the torus's seam, so
the sphere's two edges there are shared with two different torus faces.
Lifting only the both-shared scope leaves that pair refusing, at 12v1:
the sphere is `Structural`, and the torus is stuck by `unsigned_by_row`.
The other two bodies do not need it. With the both-shared scope alone
lifted, each of their two sphere/torus pairs, asked by itself, reads
`Embedded` (612 or 864 splits).

**The whole solids with both scopes lifted.**

| union | reads | splits | time |
|---|---|---|---|
| donut ∪ ball | `Embedded` | 5,471 | 661 s |
| ball ∪ donut | `Embedded` | 5,479 | 667 s |
| spline edge | `Uncertified { 8v3, 10v1 (both Torus), Edge 5v3, Departure }` | 54 | 20 s |

Each of the first two holds a second sphere/torus pair with the same
corners. On ball ∪ donut it is `3v1`, `4v5` at 5v1 and 10v1; asked alone
on main it refuses at the root too.

**The spline body has two more obstacles.** Neither is this row's:

- *Two torus faces across the torus's own seam* (`8v3`, `10v1`, which
  also refuses alone on main; `6v1`, `10v1` at Edge 6v3). A shared
  coordinate line meets a section spline at a decided angle. Filed as
  `embedchart/a-toruss-coordinate-line-corner-beside-a-projected-section-row-is-read-by-no-corner-reading`.
- *The sphere against the third torus face* (`5v7`, `10v1`, Edge 28v1),
  with the scopes lifted: 1,293 splits to the depth floor, 330 s, at 13v1
  and 14v1. There both faces are presented, each as a run on past the
  shared edge, and `past_read` reads such a side only against a partner
  whose zero is on the shared cell. So the one-shared run is not enough
  where the partner runs past too. Filed as
  `embedchart/two-faces-each-read-by-a-run-past-one-shared-edge-at-its-vertex-are-parted-by-no-separator`.

**The choice.**

- **A (recommended): read the run on a sphere and a torus** for two rows
  read by their enclosures, on a reach under a turn read off each edge's
  row. The both-shared straight angle comes first: it is the whole of
  what the two unions about (1,1,0) meet. The one-shared one is a second
  unit, needed only by the spline body, which it does not finish alone.
  `embedchart/a-spheres-corner-of-two-shared-circle-arcs-one-conic-cannot-confirm-is-read-by-no-run`
  is the same gap for circles, and its pin
  `two_shared_conic_arcs_on_a_spheres_chart_are_given_no_run` turns.
- **B: keep the refusal.** It is truthful and costs nothing: the walk
  ends on the same one after 858 to 1,672 splits.

`stuck_together` needs no change under either.

**Ratified text.** Neither changes a sentence. "A side" already reads the
two edges "as one curve through the vertex, where the chart has that
reading"; A gives two more charts the reading, and B is a chart without
it.

**Probes.** `probes/stuck-junction/` at commit `cd9e99a931` of
`embed/stuck-junction-trace`, taken out of the tree in the next commit:
the patch to `injective.rs`, the crate that asks the question, and the
check scripts, with a README.

## Built: choice A, both edges shared (2026-12-22, `embed/section-run-through-junction`)

**Review tier: dual, letter H**, logged here before any draw (it admits
certificates on two more charts, and a mistake there is a silent wrong
verdict).

**What it reads.** A corner whose two edges are both shared, at an
undecided lean, is one run on any chart where each edge reaches under a
turn on every periodic axis (`shared_run`, `injective/one_run.rs`, read
off each edge's own row). It replaces `ruled_run`, and covers the
both-shared use of `walls_run`. `walls_run` stays for a torus's
one-shared wedge, which is not in this unit.

**The scope is wider than the two charts the trace asked for.** It is a
sphere and a torus; a cylinder and a cone, where a conic carrier is no
longer asked, so they read two shared section splines too; and a spindle
sheet, whose chart collapses at both apexes as a sphere's does at its
poles. No body is known to reach a spindle's. On a cylinder and a cone the
read edge's own reach is asked too, which `ruled_run` did not.

**The five points**, each argued at the guard that holds it:

1. *Under a turn, edge by edge* (`shared_run`), decides only how an edge
   past a turn is typed: `Structural`, not split cell by cell. What is
   presented rests on the checks on the rectangle, the next two points.
2. *The run as a whole may pass a turn; the part read may not.*
   `graph_read`'s `clear` refuses a rectangle a turn wide across the
   columns. Along them, columns a turn wide would hold a copy of the run's
   own entry point, which `apart` refuses. Every other part of either edge
   in reach is another run, held off by `apart`.
3. *Collapsed rows.* The run's rectangle, as grown to both edges' reach, is
   asked `chart_regular`: a sphere's poles, a cone's apex, a spindle's two.
   An arc through a pole has no chart row, so its corner is unread before
   its reach is asked.
4. *The side* is the loop's: the read edge's traversal. The lean does not
   tell a cusp from a straight angle; the other edge's advance along the
   columns does (`curve_onward`).
5. *Brackets.* Every reach is the outer range of the bracket's, so a coarse
   bracket refuses.

The corner's reading carries the answer (`Reading::Run(SharedRun)`, minted
by `shared_run` alone), and `graph_read` reads the run under it.

**What moved.** Each body below was refused and is a union of two bodies
whose surfaces meet only along their section, cut there, so no two faces
meet elsewhere.

| body or pair | before | now |
|---|---|---|
| ball ∪ donut about (1,1,0), whole | `Uncertified` | `Embedded` (5,538 splits) |
| donut ∪ ball, whole | `Uncertified` | `Embedded` (5,530 splits) |
| ball ∪ a rod *revolved* about `y` (radius 0.2, turned 0.7 about `z`, moved 0.1 in `x`), its sphere/cylinder pair | `Uncertified` | `Embedded` |
| donut ∪ moved ball (the spline edge), whole | `Uncertified` | `Uncertified`, at 12v1 |

An *extruded* rod does not reach the case: its wall is two faces, each
sharing one of the section's halves, so its pairs refuse at the one-shared
straight angle.

**The sampled checks.** In a scratch build each presented cell that read a
run was logged, with both edges' rows, over the pairs `2v3`, `5v1` and
`1v5`, `3v3`. 74 distinct cells at 6v1 and 8v1, 200 points each: 14,786
points decided off the section (6,214 on the face, 8,572 off it), no point
on the wrong side, and none outside its rectangle. The face was read from
the other carrier's implicit and its connected piece. 16v1 is not covered:
its pair refuses before a cell there reads the run. Committed is
`a_run_presents_the_faces_part_of_the_cell_on_random_edges`: random edges
on a cylinder, a cone, a sphere and a torus, held against their own
control points.

**What still refuses**, each a row in `presentation_rows::sphere_run_rows`
or `shared_run_rows`: a decided angle a thousand times ε; a cusp; either
edge past a turn; the overlap of a run past a turn, from either side; a run
a turn long in the cell; a next edge that folds inside the columns or comes
back into the rectangle; a copy of either a turn on; a collapsed row in the
rectangle, reached by the cell or by growth, and an arc through a pole; the
partner on the same side; coarse brackets.

**A second crossing near the junction.** Two faces that share both edges at
a straight angle and are not tangent there have the section as their whole
intersection *near enough* the vertex. A cell of finite size can hold more:
where the two are nearly tangent the section's other branch passes close by.
`a_second_crossing_beside_the_junction_is_not_parted` is such a pair, both
faces presented by the run in cells that hold the second crossing, and it is
not certified.

**Mutants**, each red on a named row (switches in a scratch build):

| condition removed or flipped | a row it turns red |
|---|---|
| the read edge's reach under a turn | `a_spheres_two_shared_arcs_that_are_no_run_are_not_read` |
| the other edge's reach under a turn | the same, and the cylinder's, cone's and torus's turn rows |
| the lean undecided | the same sphere row |
| the other edge's advance, on every piece | `a_cusp_of_two_shared_edges_is_no_run` |
| the same, on the pieces past the first | `a_next_edge_folding_inside_the_columns_is_no_run` |
| `R` under a turn across the columns | `a_run_a_turn_long_in_the_cell_is_not_read` |
| the read edge's other runs apart | `a_spheres_run_past_a_turn_together_is_read_only_off_its_other_runs` |
| the other edge's other runs apart | `a_next_edge_coming_back_into_r_is_no_run` |
| a copy a turn either side, each of the four (`u`, `v`; up, down) | `a_strand_whose_copy_a_turn_on_is_in_r_is_no_run` |
| off a collapsed row | `a_spheres_run_is_not_read_on_a_rectangle_reaching_a_pole` |
| the same, asked before `R` grows | `a_run_grown_to_a_collapsed_row_is_not_read` |
| a spindle's apexes | `a_spindles_run_is_read_off_its_apexes_only` |
| the face's side flipped | `two_shared_arcs_of_a_sphere_are_one_run_on_the_loops_side` |
| the other edge's lift through the vertex | `a_spheres_run_past_a_turn_together_is_read_only_off_its_other_runs` |

The random-edge row goes red too on the advance, `R`'s turn, both edges'
other runs, the collapsed row, the side and the lift. On the two it was
written for, the later pieces' advance and the other edge's other runs, it
was red on each of eight seeds, within 48 cases of the 120 it runs.
With neither edge's reach asked it stays green (16 seeds): that check types
an edge, and no presentation rests on it.

**Time.** 660 s a solid. 22 of 30 stack samples are in cutting a section
edge's net to a window:
`embedwalk/every-cell-of-a-walk-restricts-an-edges-net-again-and-most-of-a-section-pairs-time-goes-there`.

**Left**: the one-shared half,
`embedchart/a-shared-section-edge-running-on-along-an-unshared-one-at-a-straight-angle-is-read-by-no-run-on-a-sphere`,
and the spline body's two rows above.
