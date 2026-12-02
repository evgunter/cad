# EMBEDCHART re-measure: tree STUCK, half-slate a

MEASUREMENT ONLY, never merged. Lane `embedchart-remeasure-stuck-a`.

**Tree.** `origin/embed/stuck-typing` at `e8d3e2cd5f` (EMBED's PR 7974:
`departure`'s both-stuck return replaced by a split unless the two
parts are stuck at a common point, `stuck_together`; verdict-read
merged). Its base is EMBED's landing branch `66370b338c`, **not current
main**; measured as it stands, main not merged in.

**Harness.** This branch is `origin/embedcorner/remeasure-stuck`
(`140111aea`, EMBEDCORNER's port: census door `TMP_GATE`, departure
trace `TMP_TRACE`, `Structural@line` sites), plus one
`MEASUREMENT ONLY:` commit: every `Local` return in `injective.rs`'s
presentations records its line, so the trace prints `Local@<line>` for
any presentation (EMBEDCORNER's port named only two). Sites used below:

- `Local@3262` = `present_chart_in`, `!sides_are_the_faces(...)` (a
  clip's side not covered by its edges, run on);
- `Local@4150` / `Local@4160` = `zero_of`'s two `Local` arms (none seen);
- `Structural(...)@5139` = `beside_curve`'s unread corner
  (`Stuck::Vertices`);
- `R:both-stuck(stuck_together)` = the tree's remaining both-stuck
  return (both parts `Structural`, stuck at a common point, no split);
- `D:Depth` = the pair split to depth 40; the trace prints the last
  split pair's two presentations.

The walk stops a solid at its first refused pair, so a refusing solid
shows one exit. Counts are door asks (a body validated twice is asked
twice). **Profile: dev** (`test`, unoptimized) for every run; timings
are dev wall seconds, one test at a time (`--exact --test-threads 1
--nocapture`), `CARGO_TARGET_DIR` outside the checkout.

The scalars asked are whatever each test builds: the `sweep` rows below
build at `f64` only; the editor-core rows add `Sym<f64>` and `Interval`.

## 1. `coaxial-walls-glued-across-a-circle-read-one-side-with-no-zero` — HOLDS

Enumerated: the row's reproducer, two of the 29 editor-core/viewer
corpus rows the census lists refusing at `1v19`/`3v1` across `20v5`
(the row's 20 plus 9 slow), and the row's two unit pins.

| witness (dev s) | test | asks | exit |
|---|---|---|---|
| `editor-core::all coincidence_door::a_bushing_stacked_on_its_own_axis_glues_its_walls` (26.5) | pass | 4 `f64` + 6 `Sym<f64>`, all `Embedded` (`splits: 0`, every pair `by_kind`) | — |
| `editor-core::all m4_pr8_corpus::every_document_evaluates_green` (89.7) | pass | 584 `f64`, all `Embedded` | — |
| `editor-core::all m10_p_fence::the_corpus_evaluation_at_interval_has_the_f64_outcomes` | see below | | |
| `topo` `injective::presentation_rows::two_walls_glued_across_a_circle_of_two_arcs_certify_beside_its_joint` | pass | (unit) | — |
| `topo` `injective::presentation_rows::a_face_through_the_unshared_arc_of_a_side_is_not_certified` | pass | (unit) | — |

All 256 `injective::` unit tests pass on this tree (2.9 s).

**Cause.** No exit. The bushing's asks are all `Embedded` with no split
at all: every candidate pair is discharged by kind before a cell is
walked, so neither the missing zero nor the periodic cover is reached.
Not traced which reading discharges it (the cover landed with PR 7322,
which the row's last section already measured passing). The other 27
corpus rows were not run one by one; the whole corpus at `f64`
(`m4_pr8_corpus`) holds, which is the document they share.

## 2. `zero-of-reads-local-where-a-shared-vertex-is-the-corner-of-no-one-clip-pair` — PARTIAL (2 hold, 2 MOVED)

Enumerated: the row's four named tests (the reproducer, the candidate
cylinder/torus instance, the two `embed/iso-end` census tests).

| witness (dev s) | test | asks (f64) | first refused pair, exit |
|---|---|---|---|
| `germ_circle_torus::a_coaxial_seam_on_the_torus_is_placed_by_its_arc` (11.4) | pass | 4 E, 3 R | torus `3v1` × torus `4v3`/`7v3`/`5v5` across `16v1`/`17v1`/`18v1`, `Depth` 40: one torus `Of[Side]`, the other `Local@3262` (`sides_are_the_faces`), the cell at `u ∈ (π/4, π/4+7.7e-4)`, vertex `7v1`/`8v1` in reach |
| `germ_plane_torus_chord::tangs_tube_on_a_latitude_builds_its_true_body` (20.4) | pass | 19 E | — |
| `a_minted_vertex_on_a_curved_face::a_wedge_on_the_ruling_answers_every_op_in_both_slots` (3.7) | pass | 26 E | — |
| `parallel_cylinder_join::a_seam_lying_on_the_other_wall_joins_along_the_carried_ruling` (11.8) | pass | 21 E, 6 R | 4: cylinder `3v1` `Of[Past(XHi)]` × cylinder `4v1` `Local@3262`, vertex `12v1`, `Depth` 40; 2: plane `2v1` `Structural@5139` (unread corner, `9v1`) × cylinder `4v3` `Local@3262`, `Depth` 40 |

**Cause.** The row's exit (`zero_of` refusing `Local`) describes none of
the refusals: no `zero_of` `Local` site appears in any trace. Where the
two tests still refuse, the curved cell is refused one step earlier, at
`present_chart_in`'s cover check (`sides_are_the_faces`: a clip's
edges, run on, do not cover the cell's side), in a cell that starts on
the face's own chart line (`u = π/4` for the torus, `u = π` for the
cylinder) beside the shared vertex. The candidate instance (`tangs_tube`)
and the minted wedge now hold.
