# EMBEDCHART — the cover check at a clip's end (implementer brief)

Unit rows (`work/embedchart/`):
`zero-of-reads-local-where-a-shared-vertex-is-the-corner-of-no-one-clip-pair`
(P0, the carrier; re-scoped 2026-12-02 to this exit, its title says so)
and `vacuous-reads-a-cell-at-a-corner-local-at-every-depth` (P0, rides
with it). Branch `embedchart/clip-end-cover`. Review tier: **dual**
(two reviewers, concurrent on one frozen head): the check you change is
what stops a curved face being presented in a cell its clips do not
cover, so loosening it wrongly certifies a crossing.

Read `briefs/trace-then-fix-common.md` (same branch) first; it binds.

## The exit

`present_chart_in` returns `Local` at `!sides_are_the_faces(..)`: a
clip's edges, run on past their ends, do not cover the cell's side.
Every witness below refuses there, at depth 40, in a cell at or past
the end of a clip's edge — on main and on stuck-typing's head alike
(`measure/remeasure-main-a.md`, `measure/remeasure-stuck-a.md`).

## Witnesses

- `germ_circle_torus::a_coaxial_seam…` (3 of 8 asks; torus cell at
  `u = π/4`, its clip's edge's end), and
  `parallel_cylinder_join::a_seam_lying_on_the_other_wall…` (6 of 28).
- The three `germ_plane_torus_chord` corner-shape tests (bar, box edge,
  one-face torus; the bar's cell straddles the edge's end at
  `v = 2.7300758`).
- From `a-shared-vertex-the-chart-holds-on-one-clip-only-reads-no-zero`:
  `every_wedge_through_a_full_turn_collar…` (18 of 292, the lone
  clip's end beside a seam) and the two `emit_union_seam_rank` tests
  (two halves of one cylinder, both `Local` there).
- From `departure-reads-no-curved-corner-off-its-shared-edge`
  (`measure/remeasure-main-b.md`, "the partners"): the 12 pairs whose
  cylinder is `Local` at `present_chart_in`'s reflex arm
  (`!sides_are_the_faces`) against a plane stuck at an unread corner.
  Your fix may turn only the cylinder's half of these; say what each
  then exits at.
- Unit rows in `injective.rs` whose names say they pin this
  (`zero_of_reads_a_shared_vertex_on_one_clips_side_through_it` and
  the rows the vacuous row's "one line by key" section names).

## The question to answer by tracing

Why do the clip's edges, run on past their ends, not cover the cell's
side there: is the run-on stopped short at the end of the stored edge
range (so the cover is missing a piece the face really has), is the
cell genuinely partly outside the face (so `Local` is right, and the
answer is a split, a vacuous reading, or a presentation of the face
with its corner), or is the rounding of the end itself the gap? The
vacuous row's "corner shape, traced" section and its last section
asked whether `vacuous` should follow `present_chart`'s run-on; settle
that with the trace. Name which, per witness, before fixing.

## Siblings

`embedchart/unparted-vertex` (two presented faces at a vertex alone,
no separator) is live on the same file at the same time. Its fix is in
the separators; yours is in the presentation's cover check. If either
changes what the other reads, both say so.
