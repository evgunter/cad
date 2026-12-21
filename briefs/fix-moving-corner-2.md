# Fix pass: the moving corner, part 2 (PR 9706)

You are the implementer of a fix pass. Before anything else, read `CLAUDE.md` and
`docs/prompts/implementer-discipline.md` in full.

Then read:
- PR 9706's body and comments, with `gh api` REST only;
- its two reviews, verbatim on the branch
  `analysis/second-reviewer/embed-moving-corner-anchored`:
  `analysis/second-reviewer/embed/PR-moving-corner-anchored/R1-report.md`
  and `R2-report.md`.

Their probes are on two branches. Take what you need from them, but do not merge them:
- `embed/moving-corner-2-review-b246e5` (`254027a4a8`), R1's. It has the
  `REVIEW_MUT` mutants and the `review_probes` rows, among them `probe_e`.
- `embed/moving-corner-2-review-fea8ec` (`fa8cecc740`), R2's. It has the
  `REVIEW_MUTANT` mutants and four probe rows.

Work on `embed/moving-corner-anchored` (head `29f5b00cba`). Merge `origin/main` into it first.

Keep to the items below. The rules:
- merge-only; never rewrite history;
- no `Co-Authored-By` trailer;
- name no model;
- do not open a PR.

## Taken (all must land)

1. **Pin the production chain** (R1 M1 MAJOR; R2 M3). Today no committed
   row reaches the composed read through the presentation. Every
   composed or kinds row hand-builds its `Origin` or `Recorded::stated`
   records, and `floor()` writes `facts.end_pins` by hand.
   - Add rows that run the real chain:
     tier 3 keeps the end pins (`validate.rs`) → `Certificate::ends` →
     `validate::end_pins` → `Tier3Facts::end_pins` → `Facts::of` →
     `Facts::pin` → `two_edges` / `planes_through` → `sign_on`'s
     composed arm.
   - Start from R1's `probe_e` (floor → `present_plane` → `planes_through`
     → `sign_on`, with a vertex shared alone) and R2's four probes.
   - The rows must turn red under each of these mutants:
     - R1's `R6` (tier 3 keeps no end pins);
     - `R7` and R2's `pin_swap` (the other end's pin);
     - `R8` (`Facts::of` drops the pins);
     - `R9` (`Certificate.ends` swapped);
     - `R10` (the vertex anchor ignores check 3's verdict). This is a
       must-refuse guard: a row must show the stored vertex lifted off the
       plane is refused, not signed;
     - `R11` (the vertex-alone arm returns `Psi::Linear`).
   - Where a mutant cannot be reached by any row inside the cost bar, say
     why in the report, and do not force it.
   - **A body.** If a committed body row (sweep, or editor-core's
     round-hole ask) can reach the composed read inside the cost bar,
     add it.
   - If none can, do two things:
     - commit the harness that measured the round-hole asks, as an
       `#[ignore]`d row or a probe a person can re-run;
     - say in the filings (item 6) that nothing in the fast set re-takes
       those numbers.
2. **The sliver's count** (R1 m2, R2 M1). The form `|ψ(c)| + r` within
   `s = (|ψ(c)| + r)/sin α` is right. The count in words is wrong:
   - Spelled from `e2`'s end, `r ≤ pin1 + pin2`, so the worst point is
     past the separator by three residuals, each decided at the band.
   - Spelled at the stored vertex, it is two residuals (one pin per rim).
   - On the `e1` fallback with no pins, tier 3 does not bound `r` at all.

   Say exactly this everywhere the count appears:
   - `injective.rs` around 261–274;
   - `two_edges`' comment;
   - the three hold claims;
   - the sliver work row.

   The argument is restated at several sites (R1 style). Keep one full
   statement, and point to it from the others.
3. **The module doc contradicts itself** (R2 M2).
   - `injective.rs:253` says faces meet unread "only within a slab no
     deeper than ε off the separator". The next paragraph concedes up to
     `|ψ(c)| + r`. Make the first sentence true: it holds except at the
     listed sliver.
   - R2 S11: when the other rim is near π/2, the quadrant arm can drop
     face points in the sliver rather than read them past a separator.
     State that alongside the sliver.
   - R2 S10: `injective.rs:82`'s "within the band, in metres, of a
     corner's other edge" no longer holds where `r` can be two pins.
     Fix it.
4. **What a `Band` record shows** (R1 m1, R2 N2). Check 5 discounts
   rounding before it decides (`charged_distance`), and `Recorded::of`
   stores the discounted distance. So a `Band` pass bounds the residual
   by `band.zero` plus that rounding, not by `band.zero`. R1 measured
   1.0000048 ε at 1 m and 8.8 ε at 1000 km.
   - Make `DecidedBy::Band`'s doc and `recorded.rs`'s "all it shows is
     that the residual is within the band" say this.
   - Name it as the same concession the one-fact read already makes.
   - End pins carry no discount: say so where they are counted.
   - The code does not change.
5. **The record type is closed by type, and fails loudly** (R1 m4, m5;
   R2 N3, S7).
   - Bound `Recorded::crossed<U>` so that no `Recorded` of a dual can be
     minted.
   - `Recorded::of` must refuse a decision that is not `Zero`. A typed
     error or a panic naming the misuse are both acceptable; the
     project's style is fail-loud.
   - R2 S6: at the composed arm's `(At(_), Through(_))`, check that the
     `At` vertex is the pin's vertex, rather than relying on
     `planes_through` listing only `v`.
6. **The filings carry the measurement** (R1 m7, R2 M4).
   - Edit the open P1 row
     `a-round-hole-over-a-document-box-spends-the-pair-budget-on-the-departure-at-its-notch-corners`
     with what this PR measured: asks 11 and 17 `Embedded`. For 13 and
     19, give their verdicts, or say they were not measured.
   - Say where the harness lives (item 1).
   - The closed box-body row still ends on part 1's "S1 alone does not
     certify them". Bring it up to date.
   - Say, as 9666's row did, what in the suite re-takes these numbers,
     or that nothing does.
7. **Claims stated as broadly as the evidence** (R1 m3, R2 N1). "No f64
   verdict can move" is not by construction:
   - the spelling moves `o` and both chords for every pinned two-line
     corner at every scalar;
   - the one-fact read now also applies to `Anchor::At` and to `e2`.

   Say that it held over the rows measured, and name them: R1's three
   f64 body rows, and R2's six f64 rows and four Interval rows. Fix this
   in the PR's claims as they appear in the code docs and the work row.
8. **`floor()` states pins production cannot hold** (R1 m6).
   `corner_on_its_edge_rows.rs:511-524` records 1 mm `Value` pins "as
   check 2 would hold them". Check 2 would refuse them. Either:
   - make the naming row's pins ones check 2 keeps; or
   - say the row tests the shared spelling's naming alone, in a state
     the floor states by hand.
9. **Remove the dead refusal** (R1 n1 and style; R2 S5). The guard behind
   `AnchorRefused::FrameNotARotation` is a constant: `RigidMotion::rounding`
   is `(0, 0)` at `Interval`, so it can never fire.
   - Remove the variant, the `Result` and the `.ok()?`.
   - Remove the "refused … never read by value in its stead" sentence
     (`injective.rs:20607-20609`).
   - Remove the turning-frame row's defence of it.
   - If a non-rotation frame can reach the read in a way you can build,
     say so instead, and pin it.
10. **One spelling of each incidence read** (R1 style; R2 S2, S3; R1 n3).
    `incidence_recorded_at`, `line_recorded` and `point_recorded`
    (`pcurve_cache.rs` 15448, 15873, 15910) re-spell `incidence_at`,
    `incident_as`'s line arm and `point_incident`.
    - They have already drifted: the record path skips the
      `skip_incidence` mutant switch, and skips `place.shown`.
    - Make each plain read the record read with its record dropped, or
      both call one body, so that the two cannot differ.
    - The `ran: &mut bool` side channel is written twice
      (`pcurve_cache.rs` 13003 and 13062, plus `validate.rs`'s
      `end_pins`). Fold it into one "certify, else derive" helper if that
      is cheap; say if it is not.
    - `end_residual` (`certify.rs:5067`) is a third copy of the
      Zero / exceeded / escalated match. Share it with `check_residual`
      and `residual_verdict`.
11. **Docs that are stale or wrong** (style, both). Each of these is a
    sure or likely item:
    - `rest_facts.rs:651`: `keep_first` opens with `keep_once`'s doc line,
      and `keep_once` has none.
    - `sign_on`'s doc (`injective.rs` 20345–20348, 20531–20533) names only
      the line edge and three parts. Describe the vertex anchor and the
      composed sum.
    - `corner_on_its_anchor` is titled "read in three parts" and lists four.
    - The rows file's header (`corner_on_its_edge_rows.rs:1-3`) and
      `a_corner_piece_names_the_edge_its_origin_is_the_end_of` speak of
      "the line edge … three parts".
    - `work/embed/shown-to-cross…md:47` and the box row (`:250`) name
      `corner_on_its_edge`.
    - "Check 3" names two different checks (R2 S4):
      - tier 3's vertex-on-plane check;
      - the end pinning inside check 2.

      Give each one name, and use it in `certify.rs:2440`, `Origin`'s
      doc, DESIGN and the work row.
    - Parenthesise the spelling condition at `injective.rs:8917-8921`.
    - `recorded.rs:75`'s "charge" means something other than
      `charged_distance`'s charge. Rename one of them.
    - `docs/DESIGN.md:1133-1135`: "as before" is history inside present-tense
      text. State it as it is now. Also state that `e1` wins where both
      edges are shared (R1 claim 10).

## Argued down (do not do)

- The `value` payload unused for `Identity` and `Band`, and an enum
  with one payload (R1 style, likely): your call. Do it only if it
  falls out of item 4 or 10.
- `checked` setting `pin: None` (R1 style): item 1's rows replace this
  need.
- DL5.3 restated at six sites (R2 S8, unsure): leave it.
- `Tier3Facts`' `insert` against `keep_first` (R2 S12, unsure): leave
  it unless you find that a second write can differ.
- `Debug` hiding `ends` (both, unsure): leave it.
- The sum folded in f64 round-to-nearest (`R5` / `sum_nearest`):
  equivalent at row resolution.
- DESIGN's principle beside the sliver (R1 n2, R2 N4): the sliver is
  already listed, with an open P2 row. DESIGN's principle is not
  edited here.

## Checks before you report

- fmt, and clippy `-D warnings` for topo, geom-brep and sweep (all
  features and targets).
- `scripts/run-gates.sh`.
- The rustdoc step for topo and geom-brep.
- `python3 scripts/work.py lint`.
- topo's lib fast set whole, at the gate profile, and the five sweep body
  rows R1 ran.
- Re-run every mutant both reviews ran, and the author's five, and report
  which rows each turns red. Item 1's six must now be red, or you must
  say why one cannot be.
- Time each new or edited row alone at the gate profile. The bar is
  0.25 s for a row in a file the diff edits.
  `a_straight_corner_sharing_one_edge_is_parted_in_every_pose` read
  0.20–0.22 s: time it again.

Commit on `embed/moving-corner-anchored` and push.

Report to the orchestrator session `session_018u3gVFQSECnnYvnvggrF2a`
with the claude-code-remote `send_message` tool. Begin the message with
`MOVING-CORNER-2 FIX PASS <head>`. Then:
- go item by item;
- list the mutants with their red rows;
- give the times and what you ran.

Then end your turn.
