# Fix pass: the rest head's three strata (PR 9718)

You are the implementer of a fix pass. Before anything else, read `CLAUDE.md` and
`docs/prompts/implementer-discipline.md` in full.

Then read:
- PR 9718's body and comments, with `gh api` REST only
  (`gh api repos/evgunter/cad/pulls/9718 --jq .body`;
  `gh api "repos/evgunter/cad/issues/9718/comments?per_page=100"`); `gh pr`
  porcelain does not work here;
- its two reviews, verbatim on the branch
  `analysis/second-reviewer/embed-strata`:
  `analysis/second-reviewer/embed/PR-strata-R1-report.md` and
  `PR-strata-R2-report.md`.

Their probes are on two branches. Take what you need from them, but do not merge them:
- `embed/strata-review-7a4c3c` (`ccd4081f09`), R1's. It has the
  `STRATA_MUTANT` switches (1 to 13) and the probes in
  `part_distance::strata_review`, among them a seeded oracle and
  `probe_the_double_against_the_placement`.
- `embed/strata-review-b902f6` (`26d8baebc2`, with the mutant switch at
  `cffe3e80f0`), R2's. It has the `STRATA_MUT` switches (A1 to A4, M1 to
  M10, M4b, M6a, M6b) and `clearance::strata_probe`, a closed-form oracle
  on a cube top, a disc and a cap.

## The base

Work on `embed/rest-head-strata` (head `a3a86a0c8b`). It is stacked on the
placement, PR 9713 (`embed/rest-trim-bound`), whose own fix pass has just
landed. **First merge `origin/embed/rest-trim-bound`, then `origin/main`.**

The placement's fix pass moved code this unit shares:
- `plane_feet` and `by_projection`'s hull, now pinned there;
- a single helper for the foot-to-station idiom;
- `stop_clear` taking a reach;
- `Near`'s premise, now checked at the function.

Resolve the conflicts by keeping the placement's fixes and re-applying this
unit's change on top: the hull whenever the chord's length is not decided
within a factor of two. Resolve `.config/nextest.toml` hunk by hunk, keeping
both sides, and never take a whole side. Re-run this unit's rows after the
merges, before you change anything else.

Keep to the items below. The rules:
- merge-only; never rewrite history;
- no `Co-Authored-By` trailer;
- name no model;
- do not open a PR.

## Taken (all must land)

1. **Pin the curved-against-a-line foot term** (R1 M1, DEMONSTRATED: a
   wrong `true` under the mutant). The term is
   `+ s.d1.dot(d)/d.dot(d) * s.step` in the foot parameter of `off_edge`'s
   line arm. Today the edge row's one curved piece sits mid-span, so its
   feet's range never decides. Add a curved piece across, or near, an
   edge's end, where the feet's range is the deciding thing. R1's probe
   (an arc across the end of the cube top's edge, read within 1e-3) is a
   start. The row must turn red under that mutant.

2. **Pin the circle's height term** (R2 MINOR-1, DEMONSTRATED: a wrong
   `true` under M7, `√(h²+k²)` taken as `|k|`). Every circle piece in the
   edge row lies in the circle's plane. Add pieces above and below the
   arc's plane, from R2's disc and cap probe. The row must turn red under M7.

3. **Pin the `plane_feet` hull rule, and the defect it fixes** (R1 M3;
   R2 MINOR-2; both DEMONSTRATED by surviving mutants).
   - Under the old rule (`lo(length) <= 0`), the pyramid's twelve apex heads
     end on `Cuts`, at 58,552 cuts against 10,348. Pin it with the
     head-cut counter this unit adds: a row that asserts, on the pyramid,
     every head's stop and a cut budget near what you measure. That row
     must turn red under the old rule.
   - Pin a piece square to the plane, and a `PartAt::Point`, if the
     placement's fix pass has not already; check its rows first.
   - **The causal story** (R2 NOTE-1). The body, "Built: item 3" and
     `plane_feet`'s doc say the stall came from such a chord being read as
     a line with no decided direction and placed `Undecided`. R2's mutants
     say otherwise:
     - no hull at all gives 144 `Floor` at 10,344 cuts, with no stall;
     - the old split stalls.

     Find the mechanism by measurement, or state only what was measured,
     and correct all three texts to match.
   - Say why a factor of two, or that it is a choice, and what moving it
     costs.

4. **`inside_span`'s strictness** (R1 M2; R2 NOTE-2). Today every span's
   brackets have no width, so the near side of a bracket and its far side
   are one number. Add a row with a span whose end brackets have width (a
   hand-built `Interval` span), so taking the near sides goes red. If you
   find it truly cannot decide a verdict, say so at the site, with the
   argument, instead.

5. **Exercise the surface stratum's other arm** (R2 MINOR-3; M8
   survives). That arm is a curved piece, or any piece over a non-plane
   carrier, placed by itself at reach `d`. Add a row on a cylinder (a
   seamless drum's wall, as in R1's probe), where it can answer `Inside`,
   that turns red when that reach is read as 0. If it cannot turn red,
   because `off` floors the reach, say so in the row's doc.

6. **Item 3's text against the code** (R1 M4, contract). The work row's
   item 3 says an edge's feet must lie in its span "past the end vertices'
   error". The code reads past the end vertices' brackets. Make the code
   read past the end vertices' certified error, as the placement reads a
   stop's. Or, if the brackets are sound and the error is not needed,
   correct the item's text and give the argument there. State which you
   did.

7. **The test double** (R1 N1; R2 NOTE-5). The heads row's region double
   answers `Inside` for any line or point set strictly inside the square.
   It ignores `within`, the stops' error and the station, and it never
   answers `Outside`. Replace it with the real `near_region_lifted` on that
   square, if the row's assertions then hold. Otherwise, make the double's
   doc say exactly where it is more generous than the placement, and why
   the row's assertions do not depend on that. "As the real placement does"
   goes either way.

8. **Measured claims get guards** (R1 N3; R2 NOTE-3, NOTE-4).
   - The 45° chart-turned taper is measured only in an ignored row.
     Make it a pinned row: reached at its leave, on `Floor`, and a cut
     budget. Or drop the claim from the body and the row.
   - The taper rows accept `reached <= 1.01 * leave`. A head read 1% past
     its leave is a wrong `true` that passes. Bound it by the leave plus
     what the reading may certify past it, and say what that is.
   - The turned taper's stand-down ("under ε 1e-9 the posed bodies are not
     built"): R2 ran it red under M5 at the default ε. Re-read the
     condition and its text, and make them agree.

9. **The lens wall's lost reach** (R1 N2). The section's ellipse edge
   against the other plane stopped at 2.1e-8 before and stops at 1.1e-8
   after, because `foot_on` gave the middle arm a point of an ellipse edge
   and nothing does now. Say so in "Built: item 3". The verdict is the same.

10. **The README row and the timings.**
    - After the merges, make `crates/topo/README.md`'s `cell_region` row
      describe the placement as it now stands after its fix pass, and the
      strata if they belong there. It is a description that moves with the
      code.
    - Re-time `walls_parting_shallowly_…` alone, three runs at each scalar,
      at the gate profile. Make the `.config/nextest.toml` comment agree,
      measured the header's way, alone, not "two at a time".
    - Time `every_carrier_floor_is_a_distance_from_below_across_its_singular_sets`
      alone, three runs (R1 N5: 0.197 to 0.241 s). If any run is over
      0.25 s, it goes to the slow set with a timing comment.

11. **One home for the mean value, and an outward step** (style, both;
    `likely`, with R2's soundness note).
    - "A span's enclosure, middle, derivative and step" is spelled four
      times, each with its own NURBS fallback: `Stretch::of`, `piece_of`,
      `by_placement` and `off_carrier_along`. The mean value
      `g + ∇g·c′(T)·(T − tm)` is spelled twice, from above in
      `off_surface` and from below in `off_carrier_along`. Give each one
      home.
    - R2 found `off_carrier_along`'s step built from f64 subtractions
      (`Interval::from_bounds(t0 − tm, t1 − tm)`), not rounded outward,
      for a bound from below. It is pre-existing; make the one home round
      outward.
    - Sweep every mean-value reader for the same.

12. **Names that say the direction** (R1 style, `sure`). `off_vertex`,
    `off_edge` and `off_surface` bound the greatest distance from above.
    `off_level`, `off_flat` and `off_carrier_along` in the same file bound
    the least from below. Rename one family so the name says which way it
    bounds. While there:
    - `on_surface` answers a bool, where its siblings answer a distance:
      name it for what it decides;
    - `off_surface` takes `flat`, which is a fact of the surface it is
      handed: read it from the surface.

13. **Small, from both reviewers' style sections:**
    - `off_edge`'s straight line case reads the line's own
      `Line::param_and_offset` (geom curves.rs:964, "the one spelling").
      Keep the cross form for the curved piece's derivative, and say why
      at the site.
    - Name the circle arm's direction about its centre in
      `work/conic/a-point-direction-read-about-a-circles-centre-…`, as a
      new member of that class.
    - `PAST_A_HALF_TURN = 3.2`: its doc says why the meet branch is right
      between π and 3.2, not only why 3.2 suffices.
    - `head_cuts()` reads and resets in one call, so each caller opens with
      `let _ = head_cuts()`. Split it into a reset and a read, or a scoped
      counter.
    - `piece_within` was widened to `pub(super)` for a test door. Keep the
      production visibility private and reach it from a test in the module,
      or say why not.
    - `the_taper_charted` and its `&dyn Fn` hooks on two builders serve
      only the ignored row. After item 8, keep them only if a pinned row
      uses them.
    - The vertex stratum reads the stored vertex point, a residual off the
      carrier (R2 NOTE-7, pre-existing). Say at `off_vertex` what absorbs
      that residual.
    - Three spellings of "the line over the chord from a to b" in rows
      (`part_distance.rs:3252`, `:2847`, `cell_region.rs:908`): one test
      helper.

## Argued down (do not do)

- The Lipschitz arm's place in the order: it is cost only, and both
  reviewers reproduce the author's survival.
- The circle stratum's second-order looseness for concentric pieces (R2
  NOTE-6): cost only, and the surface stratum reads them.
- `station_near` asked only in the middle arm (R2, `unsure`): cost only,
  and unmeasured.
- The README cell's length (R1 style): it is the house form of the
  table.

## Checks before you report

- fmt, and clippy `-D warnings` for topo (all features and targets, and
  lib).
- `scripts/run-gates.sh`.
- The rustdoc step for topo.
- `python3 scripts/work.py lint`.
- topo's lib fast set whole, and `tests/all` ci, at the gate profile.
- Sweep ci.
- ε at 1e-9, 1e-6 and 1e-12 on the new and edited rows.
- Re-run every mutant both reviewers ran, and the author's four, and
  report which committed rows each turns red. Items 1 to 5 must now be
  red, or you must say why one cannot be.
- Re-run the pyramid, neck, tongue and taper heads' cuts, and the 48
  EMBEDCORNER bodies' rests, and say whether any number in the body or the
  row moved.
- Time each new or edited row alone at the gate profile. The bar is
  0.25 s for a row in a file the diff edits, and 1 s for any row. A row
  over the bar goes to the slow set, with a timing comment.

Commit on `embed/rest-head-strata` and push.

Report to the orchestrator session `session_018u3gVFQSECnnYvnvggrF2a`
with the claude-code-remote `send_message` tool. Begin the message with
`STRATA FIX PASS <head>`. Then:
- go item by item;
- list the mutants with their red rows;
- give the times and what you ran.

Then end your turn.
