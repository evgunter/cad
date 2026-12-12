# PR 9028: blind correspondence coding (rules 6–7)

Coded attribution-stripped from `A.md` and `B.md` only, against
`docs/DUAL-REVIEW-PROTOCOL.md` rules 6 and 7. Not read: the unblinded
`PR-9028.md`, any other analysis file, source, or GitHub. Both reports
say they were not interrupted, and both delivered a full report with
verdict, findings, runs and a not-verified list. Both verdicts are
APPROVE-WITH-FIXES. **Neither review raised a MAJOR.**

Severity words are each report's own: MAJOR / MINOR / NOTE, plus
"style" for the numbered Style items (S*), which carry no severity.
DEM = DEMONSTRATED by execution; BI = BY-INSPECTION.

## Bilateral (8)

| # | Defect | A | B | Divergence |
|---|---|---|---|---|
| 1 | The extent reading rests on the premise that the face is its outer loop's bounded side; on a face that is the far or unbounded side of a loop that does not wind, it names slivers for cells the face fills (`injective.rs:3868-3871`) | M1, MINOR, DEM (on a body tier 3 refuses; 100% of band samples placed `In`; `parted_on_faces` parts the cell from its own face) | NOTE-2, NOTE, BI ("not new exposure, but a second consumer"; the PR fixture is not such a case) | **Yes: MINOR vs NOTE, and DEM vs BI.** Both agree it is inherited from `sheets` and that the walk's exposure needs a body tier 3 refuses or a construction-state body. |
| 2 | The pins leave several clearing arms of the reader unpinned: surviving mutants on joint boxes, the non-coordinate-line (non-iso) row arm and the latitude arm; turn copies are pinned | M3, MINOR, DEM (m1 and m2 survive, m3 red); also S8 (pin (i)'s widened-extent case passes under m1 and m2) | MINOR-2, MINOR, DEM (three mutants survive, turn-0 control red) | No. A's mutants also cover the `on_canonical_sheet` gate, the `c.capped` gate and the memo key, as one combined mutant; B's latitude mutant is caught by B's own cap-corner row. Same defect at this grain. |
| 3 | Docs describe the sphere part as a cell "its extent misses", and the module header, `parted_about_loci`'s doc and `docs/predicate-dimension-audit.md` still say only plane faces are narrowed (`clearance.rs:5491`, `5547`, `68-69`/`98-104`, `5698-5705`) | M5, MINOR, BI (also `injective.rs:150-158`) | S1 + S2, style | **Yes: MINOR vs style.** |
| 4 | A cell reaching both poles returns two slivers and falls silently to `Part::Whole` (`clearance.rs:5576-5578`); sound, but untested and at odds with the doc | N1, NOTE | NOTE-3 (second half), NOTE | No. |
| 5 | The reader is another spelling of "this cell holds none of its face", beside `cell_region`'s `Outside`, with its own clearance/band rule and nothing tying them together | N3, NOTE (names the open `work/embedwalk/two-readers-...` issue), and S3 | S3, style | **Slight: NOTE vs style.** |
| 6 | `apart`/`clear` re-spell a box-against-rectangle test over whole-turn copies; the extent reading is a second, stricter spelling of `sheets`' `Missed`, and `sheets` inlines its own turn ladder | S2, style | S4, style | No. |
| 7 | The reader's doc is about 65 lines of proof for about 100 lines of code, and its weakest step is where a finding broke it | S4, style | S6, style | No (each points at its own MINOR as the broken step). |
| 8 | `Off<'a> = &mut dyn FnMut(bool, (f64, f64)) -> bool` threaded through three functions, a side flag re-decoded at both ends | S5, style | S5, style (adds that a lint count shaped it) | No. |

Not coded as findings: both reports note the unrelated closure red
(`the_north_star_audit_has_a_row_for_every_tour_stop`) and the absence
of foreign comments (A N4, N5; B's closing line). These are process
observations, not defects of the change.

## Unilateral A (6)

| Id | Defect | Severity | Evidence | (a) MAJOR | (b) class | (c) dedup | (d) demonstrated | (e) fair | Tally |
|---|---|---|---|---|---|---|---|---|---|
| M2 | A ring row lifted through a pole (standing at `(u+π, π−v)` on the canonical sheet) is read as clear, since `on_canonical_sheet` is asked of the outer loop's extent only (`injective.rs:3842`, `3882`, `3893-3897`) | MINOR | DEM at reader level on a hand-built `Boundary` (`review_twin_ring_row`); reachability "unsure, likely not" | fails | code | one defect | yes | yes | no |
| M4 | "No ε is conceded" overstates: the column reading ends in the band-decided point door, and the extent reading takes `Boundary::extent`'s met-corner hull, an ε concession (`injective.rs:3817-3819`) | MINOR | BI, likely | fails | doc/claim | one defect | no | yes | no |
| N2 | The reader's stations land in `RegionMemo::stations`, so `decided()` and its receipt text now count them | NOTE | BI, sure | fails | code | — | no | yes | no |
| S1 | `injective.rs:3900-3909` re-spells `ChartCurve::raw` | style | BI | fails | code (style) | — | no | yes | no |
| S6 | `2.0 * chart_slack` is a second, unnamed slack scale | style | BI | fails | code (style) | — | no | yes | no |
| S7 | The pole-adjacent-cells and cone/spindle/spline exclusions sit only on the row with no scheduled follow-up | style | BI | fails | process/doc | — | no | yes | no |

Coding notes:
- **M4 vs B.** B also says its MINOR-1 falsifies "the doc's 'no ε is
  conceded' proof", but on a different ground (a degenerate cell the
  code mishandles, not an ε conceded by the door or the hull). At the
  defect grain these are different defects, so M4 stays unilateral;
  it is doc-only and fails (a), (b) and (d) regardless.
- **S7 vs B.** B mentions the same exclusions under Spec deviations
  and judges them disclosed and acceptable; it does not raise their
  lack of a follow-up. Coded unilateral A, as a judgement divergence
  rather than an unmentioned item.
- **S8** is folded into bilateral #2.

## Unilateral B (8)

| Id | Defect | Severity | Evidence | (a) MAJOR | (b) class | (c) dedup | (d) demonstrated | (e) fair | Tally |
|---|---|---|---|---|---|---|---|---|---|
| MINOR-1 | A zero-height cell (`v.0 == v.1`) strictly between the poles and within the reach gate returns `Some([])` with no row checked and the station never asked; the "no band" comment is false; `cell_hulls` makes it `Part::Vacant` and `parted_on_faces` parts it from its own face (`injective.rs:3875-3878`, `3828`, `3834`; `clearance.rs:5576`). Folds in NOTE-3's first half (`Part::Vacant` from `Some([])` untested) | MINOR | DEM (200 probe rows red at default ε, 1e-6 and 1e-12; `review_9028_cx_degenerate_parted` red); unreachable from the walk by inspection | fails | code | one defect | yes | yes | no |
| NOTE-1 | The PR body's cited pin and census runs are not on the frozen head | NOTE | measured, sure (B's re-runs on head are green) | fails | claim-only | — | — | yes | no |
| NOTE-4 | Thin pole cells `(pole, pole+1e-9)` are mostly refused by the column reading (conservative; may explain remaining deep pole splits) | NOTE | measured | fails | code (completeness, not soundness) | — | yes | yes | no |
| S7a | Row (ii)'s seam asserts exercise only the extent reading; the column reading across the seam is pinned only through the shared `apart` closure (`clearance.rs:12044-12052`) | style | BI | fails | test-gap | distinct from bilateral #2 (that one is about clearing arms; this is seam coverage of the column reading) | no | yes | no |
| S7b | Row (iii) pins exact receipt counts `(1, 0, 0, 0)` at depth 20, brittle to unrelated walk changes | style | BI | fails | test | — | no | yes | no |
| S8 | The row's split-count table and wall times are dated measurements with no guard | style | BI, unsure | fails | doc | — | no | yes | no |
| S9 | `LocalMemo::poles` reads the extent on `own` while `cell_hulls` covers the sliver on `w.surface`; no row runs a placed window (`clearance.rs:5577`) | style | BI, unsure | fails | code (style) | — | no | yes | no |
| S10 | The PR carries an unrelated diagnosis edit to a `work/lathe/` issue | style | BI | fails | process | — | no | yes | no |

Coding notes:
- **MINOR-1 vs A.** A tested fixed cells (inside the copy, edge-aligned,
  whole-turn) and 1e-9-wide cells, but never a zero-height cell; it
  never mentions the `z <= a` early return. Unilateral.
- **S9 vs A.** A lists posed windows (`w.placed`) under Not verified,
  which is not raising a defect. Unilateral B.
- **NOTE-1 vs A.** A says it took the default-ε pin leg "from the PR's
  gate" and re-ran the census on head, but does not flag the PR's
  citations as off-head. Unilateral B.

## Severity divergences

1. Bilateral #1 (the bounded-side premise of the extent reading):
   A MINOR, DEMONSTRATED on a tier-3-refused body; B NOTE, BY-INSPECTION.
2. Bilateral #3 (stale docs, "its extent misses" / plane-only):
   A MINOR; B style.
3. Bilateral #5 (third reader of "cell holds none of its face"):
   A NOTE; B style.

No divergence crosses the MAJOR line, so none bears on the tally.

## Unilateral MINORs (both directions)

- **A only:** M2 (ring row through a pole read clear; DEMONSTRATED at
  reader level; code), M4 ("no ε is conceded" overstates;
  BY-INSPECTION; doc/claim).
- **B only:** MINOR-1 (zero-height cell read `Some([])`, i.e. vacant;
  DEMONSTRATED; code).

Both directions have one demonstrated, code-class, reader-level
soundness MINOR that the reporter judged unreachable (or likely
unreachable) from the walk.

## Rule 6 tests and fair pair

- (a) fails for every unilateral finding: neither review raised a MAJOR.
- (e): both reports say they were not interrupted, and both are
  complete. Rule 4 (method relaxations) cannot be checked from the
  reports alone; neither report mentions a relaxation, and both ran
  under the same arm with the same claims. Nothing here fails (e).

## Tally

- Counts at the defect grain: **bilateral 8, A-only 6, B-only 8.**
- **Tally: A-only 0, B-only 0.** No candidate passes (a).
