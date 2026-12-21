# Fix pass: the rest head's placement (PR 9713)

You are the implementer of a fix pass. Before anything else, read `CLAUDE.md` and
`docs/prompts/implementer-discipline.md` in full.

Then read:
- PR 9713's body and comments, with `gh api` REST only
  (`gh api repos/evgunter/cad/pulls/9713 --jq .body`;
  `gh api "repos/evgunter/cad/issues/9713/comments?per_page=100"`); `gh pr`
  porcelain does not work here;
- its two reviews, verbatim on the branch
  `analysis/second-reviewer/embed-placement`:
  `analysis/second-reviewer/embed/PR-placement-R1-report.md` and
  `PR-placement-R2-report.md`.

Their probes are on two branches. Take what you need from them, but do not merge them:
- `embed/placement-review-e9e357` (`7714f8cd25`), R1's. It has the `M_*`
  mutants (environment switches in `cell_region.rs` and
  `part_distance.rs`), `P_TRACE`, `P_NOSTAND`, and the probe rows
  `probe_an_arc_standing_on_the_plane_twice` and `probe_placement_shapes`.
- `embed/placement-review-a0438a` (`06b46d167c`), R2's. It has the
  `PLACEMENT_MUT` mutants (nostep1 nooff high onedge nohull inside noreach
  posed noplane noline nostand), the fuzz rows
  `clearance::placement_probe::*`, and
  `probe_a_piece_that_leaves_the_carrier_and_returns_across_the_trim`.

Work on `embed/rest-trim-bound` (head `2b81a56124`). Merge `origin/main` into it
first: main now carries PR 9715, which fixes the recourse roster red. If 9715
is not yet on main when you start, merge again before you report.

Keep to the items below. The rules:
- merge-only; never rewrite history;
- no `Co-Authored-By` trailer;
- name no model;
- do not open a PR.

## Taken (all must land)

1. **Pin the soundness lines** (R2 M1 MAJOR; R1 MINOR 3; R2 m2). Each of
   these mutants survives every committed row today. After this pass each
   must turn some committed row red:
   - `run.high()` for `run.low()` in step 1. The margin row's fixtures are
     segments parallel to the edge, where low and high agree. Add pieces
     where they differ: a slanted segment, a segment crossing near a
     corner, an end half an ε short. R1's `probe_placement_shapes` rows
     are a start. R2's fuzz found 20 wrong `Clear`s under this mutant, so a
     fixed-seed slice of it that catches the mutant is welcome if it runs
     under the bar.
   - The plane gate (`part_distance.rs:554`), the line gate (`:563`), and
     both motion gates (`:554`, `clearance.rs:5592`). A row for each in
     which the gate's absence would give a wrong `Clear` or a wrong answer
     from `by_projection`. If one truly cannot give a wrong verdict,
     because a later check refuses it anyway, say so and pin what the gate
     does instead (e.g. `by_projection` returns `None`).
   - `off` dropped from the reach (`nooff`). It bites at `Interval`; a row
     at `Interval`, or a far station at f64 as in R1's probe.
   - No hull branch (`nohull`). A row with a part square to the plane, or
     a `PartAt::Point`, cleared by projection.
   - `Outside` on `OnEdge`/`OnVertex` (`onedge`). Both reviewers find the
     arm unreachable after step 1. Either pin it, or make those answers
     `Undecided` explicitly, say at the arm why that is the sound answer,
     and drop the mutant.
   - The past-the-band premise, which lives only in the caller (R1's
     `M_NOGATE`). Move the premise into `by_projection`: it takes the
     trim's distance from below and checks it is past the band itself, so
     its doc names a parameter it takes (both reviewers' style item).
     Then pin it.

2. **`Near`'s contract** (R1 MINOR 1; R2 m1, both DEMONSTRATED). The doc
   at `cell_region.rs:672-681` states connectivity for any piece, and it
   holds only for a piece within `within` of the carrier. The open sliver
   row's item 2 plans to call this placement on pieces off the carrier, so
   make it true at the function, not just in prose:
   - either check, from above, that the piece lies within `within` of the
     carrier and answer `Undecided` when it cannot be shown;
   - or narrow the type so that only a piece on the carrier can be
     placed.
   Both reviewers' probes (the arc standing on the top face) must read
   `Undecided`, not `Outside`, and become committed rows. Correct the doc
   to state the premise and where it is checked.

3. **The stand-down** (R1 MINOR 2; R2 m4). Today the pyramid row stands
   down under ε = 1e-10 at both scalars, it is red at ε = 1e-10 at
   `Interval` (s = 1e-6), and f64 passes at every ε measured.
   - Stand down only at `Interval`.
   - State the limit by what R1 measured: the normal's width is about
     2.6e-16 / s, so the limit goes as s·ε, not as a single ε. Choose the
     slots stood down by that law, so the row is green at every ε in the
     sweep and at 1e-10 and 1e-11.
   - Correct the P3 row's "Measured" to the law, with R1's and R2's
     traces. Correct its stale pointers (R2 m7: `part_distance.rs:538` and
     `:549`, `rows.rs:251`), and drop its two paths on the implementer's
     box, which nobody else can open.
   - Run the pyramid row at ε ∈ {1e-12, 1e-11, 1e-10} at both scalars and
     report each.

4. **"Red where" texts say what each row catches** (R1 MINOR 3; R2 m3).
   - The neck row makes no projection ask at f64. Drop the claim, or make
     the row reach the projection.
   - Check every new or edited row's "Red where" against the mutants:
     each named failure must be one some mutant shows the row red on.

5. **The author's mutants** (R1 MINOR 4; R2 m5). Define M4, P1 and P2 in
   your report, as switches or diffs someone else can re-run, and re-run
   them. The PR body will cite your definitions.

6. **One set of timings** (R1 MINOR 5; R2 m6). Re-time the four slow rows
   at the gate profile, three runs each, and make the
   `.config/nextest.toml` comment agree with what you measured. Report the
   numbers.

7. **The bound is `trim_low` less the stop's error** (R1 claim 1 NOTE;
   R2 n1). `by_projection`'s doc says the part's distance is at least
   `trim_low`; it is at least `trim_low` less the face boundary's
   certified error, as with `by_placement` on main. Say so in the doc,
   and say why that is sound against the band.

8. **One home for each repeated reading** (style, both, `sure`):
   - the foot-to-station idiom (`chart_point`, the singular check,
     `place_mid` of both coordinates), now written three times in
     `part_distance.rs` (`:489-493`, `:512-516`, `:589-593`): one helper;
   - the placement tail (`place`, then the four-arm match),
     `cell_region.rs:772-785` against `:174-186`: one function both call;
   - the quarter-of-the-reach rule, `cell_region.rs:739-745` against
     `part_distance.rs:88-93, 409, 421`: one home;
   - the `Ball` built for its radius alone (`cell_region.rs:749-752`):
     `stop_clear` takes the reach it reads. Correct `stop_clear`'s doc
     ("from a ball's centre"), which now has a caller that passes a
     distance from a piece.

9. **Small text** (both, `sure` or `likely`):
   - the stubs that answer `Near` with `Undecided` (`part_distance.rs:2146,
     2544, 2679, 2829`) say at the arm why;
   - `cell_region.rs`'s module doc names its second reading;
   - `NEAR_CUTS` says what spends it and why 64;
   - the closed row's "4 rests at s = 1e-6" also holds at s = 1e-5 (R1
     NOTE).

10. **Cost** (both, `unsure`). Every straight part beside a plane face
    past its trim now runs the projection, with a near run per stop,
    before the reading that ran before. Measure the cost on production
    part asks and on the wholeness search (`a_point_clear_of`), through
    `distance_to_face`, on the sweep body rows R1 and R2 name or two of
    your choice, before and after. Report it. If it is material, file a
    row; do not optimise here.

11. **`docs/predicate-dimension-audit.md`** (R1, `unsure`). Check whether
    a gate requires a line per `cell_region_*` predicate. If one does, or
    if the file's own rule asks for one, add `cell_region_near_gap`'s.

## Argued down (do not do)

- `RegionAsk` losing `Copy` (both, `unsure`): no defect is shown.
- The square row's own crossing test (both): it pins `by_projection`'s
  wiring against a known answer. Item 1's rows reach
  `near_region_lifted` itself.
- The `Bounded` arm with no row (R1, `likely`): item 2 decides what a
  piece may be. Pin it only if item 2 keeps a curved carrier reachable.
- `by_placement` and `by_projection` tried one after the other (R2,
  `likely`): what `by_placement` still decides there is a question for the
  open sliver row, not this pass. Note it on that row in one sentence.
- DESIGN `[topology.tiers]`: the reviewers differ on whether this reads
  the sentence directly or is a new means under it. Neither finds that
  the principle changes. The text is not edited. The closed row's "Built"
  section says "a new means under the sentence", not "reads it
  directly".

## Checks before you report

- fmt, and clippy `-D warnings` for topo (all features and targets, and
  lib).
- `scripts/run-gates.sh`.
- The rustdoc step for topo.
- `python3 scripts/work.py lint`.
- topo's lib fast set whole, and `tests/all` ci, at the gate profile.
- Sweep ci.
- Re-run every mutant both reviewers ran, and the author's three, and
  report which committed rows each turns red. Item 1's must now be red,
  or you must say why one cannot be.
- Time each new or edited row alone at the gate profile. The bar is
  0.25 s for a row in a file the diff edits, and 1 s for any row. A row
  over the bar goes to the slow set, with a timing comment.

Commit on `embed/rest-trim-bound` and push.

Report to the orchestrator session `session_018u3gVFQSECnnYvnvggrF2a`
with the claude-code-remote `send_message` tool. Begin the message with
`PLACEMENT FIX PASS <head>`. Then:
- go item by item;
- list the mutants with their red rows;
- give the times and what you ran.

Then end your turn.
