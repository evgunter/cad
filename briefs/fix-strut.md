# Fix pass: the strut's vertex gap (PR 9703)

You are the implementer of a fix pass. Read `CLAUDE.md` and
`docs/prompts/implementer-discipline.md` in full. Then read PR 9703's body
and comments (with `gh api` REST only) and its two reviews, verbatim on the
branch `analysis/second-reviewer/embed-strut`:
`analysis/second-reviewer/embed/PR-strut/R1-report.md` and `R2-report.md`.
Their probes are on `embed/strut-review-1e65e5` (`09f5a1153e`, R1) and
`embed/strut-review-7c233b` (`8646a2f81a`, R2). Take what you need from
them; do not merge them.

Work on `embed/strut-departure` (head `e510a51dd3`). Keep to the items
below. Merge-only, never rewrite history; no `Co-Authored-By` trailer;
name no model; do not open a PR.

## Taken (all must land)

1. **The `review_curved` filing is true at the head** (R1 M1).
   - At `e510a51dd3`, all four of `review_curved`'s union verdicts read
     `Embedded` (`lb` = 0.04 and 0.4, `A ∪ B` and `B ∪ A`), under the new
     measure and the old one alike (R1's probe
     `review_probe_review_curved_union_verdicts`). Check this yourself.
   - Then make every text that says otherwise true. The item this diff
     filed (`work/embed/review-curveds-union-refuses-departure-…-unmoved-by-the-vertex-gaps-length.md`)
     quotes a refusal read before the merges: withdraw it, or rewrite it
     to what is measured at the head. Fix the P1 item's closing section,
     and `crates/sweep/tests/common/departure_floor.rs`'s module doc ("then
     refuse at the departure arm").
   - The pin `review_curved_unions_refuse_departure_at_the_shared_edge_past_the_depth_floor`
     is red at the head and on main. That red belongs to GREEN's open item
     (`main-red-review-curveds-…`). Say so where this diff speaks of it, and
     do not fix it here.
   - The P1 item stays `dispatched` although nothing it names still
     refuses. Set its status as `work/README.md` says for a unit done by
     its PR.
2. **Pin the bound's upper end** (R2 MAJOR 1, R1 m1). Add a fast row over
   a chart whose partials vary across the rectangle (a cone, sphere or
   spline cell), with a gap near the band. It must go red when the
   decision reads a middle: R2's mutant 3 (partials at their enclosures'
   middles) and mutant 7 (the norm's middle), and R1's `mid`. Trim R2's
   probe `the_gap_bounds_the_image_distance_on_every_chart` to the
   0.25 s bar, or build a single fixture.
3. **Pin `present_walls`' widening** (R1 m2, R2 MINOR 2): a row that goes
   red under `unwidened` (the cell's jet without widening it to the
   vertex). If no fast row can reach it, say why, and do not force it.
4. **The doc says what the bound is** (R1 m3, R2 MINOR 1, R1 style).
   - "Exact on a constant-speed one (a plane's, a cylinder's)" is false:
     the box of a cylinder's partials over a rectangle over-reads |Φ_u|,
     and the strut's own cells read 1.147 to 1.396. Say it is exact on a
     plane, and tends to the true length as the rectangle narrows on a
     curved chart.
   - Correct the P1 item's "sharp on every chart".
   - "The callers hand `R`'s jet" is loose for `present_walls`: say what
     each caller hands.
   - The past-`R` concession's "which no reading bounds": point it at the
     item in point 8.
5. **`rect_jet`'s doc** (R2 MINOR 3). An exactly zero gap under an unread
   spline jet (the whole line) now reads one point, where the sum read
   two. That is sound, but `rect_jet`'s doc (≈`:2291`) says the whole line
   "decides nothing". Make the doc true, and pin the behaviour if a row is
   cheap (R2's probe `a_zero_gap_under_a_whole_jet`).
6. **`docs/predicate-dimension-audit.md:832`** (R1 m4, R2 MINOR 4): state
   the site's quantity as it now is. Check the other
   `self_intersection_corner_*` rows there for the same drift, and fix
   any you find.
7. **`each_solid_is_embedded` asserts a non-empty union** (R2 MINOR 5).
8. **File the past-`R` concession** (R1 N2, R2 NOTE 1), as a P3 item under
   `work/embed/`. On a spline net creased at the rectangle's side, the
   other edge's end past `R` is read with `R`'s partials, so its gap is
   unbounded in principle. R2 shows it at a helper: speed 1 to 1000 at
   the side, a 1e-11 gap reads 1e-11 m where its image is 1e-8 m. The
   same holds under the old measure, and the item should say so, with
   R2's numbers and the strut's count (24 of 160 gapped readings past
   `R`, 11 read one).
9. **One decision at the site, one name for the jet** (style, both):
   - The funnel `decide(SELF_INTERSECTION_CORNER_VERTEX, Margin::of(x), band) == Zero`
     is spelled in `on_vertex`, in `chord_on`'s `one`, and in the new row
     helper `within_band`. Give it one home that all three call, so the
     rows' premises test the real door. The constant's doc should cover
     both quantities decided there (`on_vertex`'s chart gap and
     `chord_on`'s image distance).
   - The jet is `rect` in `leaves_curve` and `jet` in `leaving_edge`. In
     `graph_read`, `let jet = rect_jet(..)` shadows a curve's `Jet`. Use
     one name for the rectangle's jet across the family, with no shadow.
     Whether the triple becomes a named type is your call; say which.
10. **`span_rows.rs:1429`**: the row doc tells history ("refused on that")
    while citing a row that is now embedded. Say what the row checks.

## Argued down (do not do)

- `graph_read` reading `rect_jet` twice for one rectangle: the spline
  door caches it.
- `Margin::of` taking a levered norm, against its door doc: not new in
  this diff.
- `#[track_caller]` on `verdicts`: leave it unless it is wrong.

## Checks before you report

- fmt, clippy `-D warnings` (topo, sweep and geom-brep, all features and
  targets), `scripts/run-gates.sh`, the rustdoc step for topo, sweep and
  geom-brep, and `python3 scripts/work.py lint`.
- `injective::` whole at the gate profile, and the strut row.
- Re-run every mutant both reviews ran (the PR body defines the author's
  three, and the reports define theirs), and report which rows each turns
  red. `mid`, R2's mutants 3 and 7, and `unwidened` must now be red, or
  you must say why one cannot be.
- Time each new row alone at the gate profile. The bar is 0.25 s.

Commit on `embed/strut-departure` and push. Report to the orchestrator
session `session_018u3gVFQSECnnYvnvggrF2a` with the claude-code-remote
`send_message` tool, beginning with `STRUT FIX PASS <head>`. Go item by
item, then list the mutants with their red rows, the times and what you
ran. Then end your turn.
