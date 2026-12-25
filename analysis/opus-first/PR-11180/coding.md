# Coding of reviews A and B, PR 11180

D = DEMONSTRATED by a run, I = BY-INSPECTION, "unl." = raised in prose with no severity label, STYLE = raised only in the style section.

## 1. Findings

| # | Finding | A | B | Coding | Class | A / B evidence |
|---|---|---|---|---|---|---|
| 1 | At `Interval`, a plane face with a non-rational spline edge sums its strip by a rounded Gauss rule (f64 nodes and weights lifted as points), not an enclosure; reached through `quad_lane::closed_form`; the docs ("integrates exactly"; B: the PR body's "every interval holds" and `.strip`) claim more | F1 MINOR; C2, C10 | MINOR-1; C2, C10 | BILATERAL, same | code | I / I |
| 2 | Nothing pins how the rim lane's plane caps compose the strip: dropping `flux - strip / nn` in `spiric.rs` `face_bounds` turns no row red that is not already red on the head | F2 MINOR; C8 | MINOR-2; C8 | BILATERAL, same | test gap | D / D |
| 3 | The new rational and spiric strip unit tests allow containment slack (±1e-11, ±1e-12), so a slightly too tight enclosure would pass (A adds: every rational case lies in z = 0) | F3 NOTE | STYLE [unsure] | BILATERAL, differs | test gap | D (no-slack probes held) / I |
| 4 | The disclosed under-bound `carrier_metric_length` has no tracker row | F6 NOTE | NOTE-6 | BILATERAL, same | doc or claim | I / I |
| 5 | `planar_face_about`'s `# Errors` omits `QuadratureUnsupported` past degree 5 (A adds: `Unimplemented` for spiric and periodic carriers) | F7 NOTE | STYLE [likely] | BILATERAL, differs | doc or claim | D (degree 6 shown to refuse) / I |
| 6 | The PR's list of readers leaves out `closed_form_of` (`props.rs:6461-6462`); same `planar_face`, so nothing reads differently | unl. (C3) | NOTE-7; C3 | BILATERAL, differs (A unl.) | doc or claim | I / I |
| 7 | The moved pin `a_leaning_far_record_reads_its_strip_through_the_closure` computes `want` from the strip formula itself and never asserts its docstring's −51/64 | F4 NOTE | - (C6 works −51/64 by hand, raises no gap) | UNILATERAL A | test gap | I (constant confirmed independently) |
| 8 | The oracle dump writes a conic by `frame().origin()`, so `plane_face_mpmath.py` cannot check an anchored ellipse, and no fixture has one | F5 NOTE | - | UNILATERAL A | test gap | I (gap); probe shows the reading itself right |
| 9 | `rotational_face` (`quad_lane.rs:655`) silently falls back to the chart origin when `face_anchor` gives nothing, bringing back the lever the PR removes; a typed refusal would be fail-loud | F8 NOTE, STYLE | - | UNILATERAL A | code | I |
| 10 | Silent spec deviation: a plane face's area changed from ‖A⃗‖ to \|A⃗·N\|/\|N\| with no line of its own in the PR body | unl. (§5 "Spec deviation (SILENT)") | - (C8 only kills an "old area" mutant) | UNILATERAL A | doc or claim | I |
| 11 | The interval fan form is about 1.5× wider than main's for a needle box read about the origin, so "1.6× tighter" does not hold for every pose | - | NOTE-3 | UNILATERAL B | code | D |
| 12 | "Any length" for `N` (`planar.rs:9`) fails at the extremes: `N·N` over- or underflows, f64 flux off 1e-6 or NaN (interval widens, stays sound) | - | NOTE-4; C10 | UNILATERAL B | doc or claim | D |
| 13 | Open row `work/onedoor/the-planar-face-reading-is-two-formulas-at-two-scalars.md` looks met (one generic function) but the PR does not mention it | - | NOTE-5; C10 | UNILATERAL B | doc or claim | I |
| 14 | `plane_cap` and `cap_about` keep separate lists of which carriers the rim lane reads (`Spiric \| Nurbs(_)` against `spiric_edge_q(..).is_some()` then `Nurbs`); drift would double-count or drop a strip | - | STYLE [likely] (matters most); rubric | UNILATERAL B | style | I |
| 15 | `every_plane_face_reads_its_strip`'s width bound (`1e3 * rounding * area`) is 10-1000× the widths seen, so it does not pin "not wider than needed"; every test face has a unit normal | - | STYLE [sure] (matters most); rubric | UNILATERAL B | style | I |
| 16 | One segment term spelled two ways: `a × (b − a)` in `PlaneRecord::segment`, `a × b` in `polygon` | - | STYLE [unsure] | UNILATERAL B | style | I |
| 17 | The doc of `segment` (`planar.rs:115-116`) does not parse | - | STYLE [sure] | UNILATERAL B | doc or claim | I |
| 18 | README `.anchor` still says every reader takes the vertex-mean anchor; the plane now reads only the lever | - (C10 "conforms with `.anchor`") | STYLE [unsure] | UNILATERAL B | doc or claim | I |

Merged:
- Row 1: B's remark that the PR's exact Bernstein form could close it; both reports' C2/C10 exceptions that cite the same gap; A's `planar.rs` "integrates exactly" doc and B's PR-body and `.strip` wording, which are this defect's doc side.
- Row 2: B's probe showing the glue correct anyway; A's note that the strip functions are pinned only as functions and the `quad_lane` tests ignore the record.
- Row 3: A's z = 0 remark, which is about the same two unit tests.
- Row 5: A's `Unimplemented` omission, same `# Errors` section.
- Row 14: B's rubric line on the duplicated carrier lists. Row 15: B's rubric line on the loose width bound.
- Row 13: B's remark that the open row's point (b) is what NOTE-3 measures (kept as its own row: row 13 is the tracker status, row 11 the width).

Split: none.

Not counted, since the report states no defect of this PR:
- A F9: a sphere row flaky under `cargo test` threads (global atomic counters); A labels it "not this PR" and CI is unaffected.
- B's reds on the head that are known main reds, and the one fuzz row that went red once under load (already filed in `work/vigil/`).
- Both reports' C7 (cost not re-measured), the drum row that timed out in both, A's C5 "did not scan for other bodies", B's C5 "didn't instrument", and B's isolation remarks.
- Rubric lines that only restate counted findings (A: F2, F3, F4, F1, F7, F6, F8; B: rows 1, 2, 12, 14, 15).

## 2. Tally candidates

None. Neither report raises a MAJOR; both verdicts are APPROVE-WITH-FIXES.

## 3. Counts

- Distinct: 18.
- Bilateral: 6 (rows 1-6).
- Unilateral A: 4 = 0 MAJOR, 0 MINOR, 3 NOTE (row 9 also tagged STYLE), 1 unl.
- Unilateral B: 8 = 0 MAJOR, 0 MINOR, 3 NOTE, 5 STYLE.
- MAJORs: A 0, B 0.
- Bilateral with a different severity: 3. Two have a label on both sides (3 and 5: A NOTE / B STYLE); one has one side unlabelled (6: A unl. / B NOTE).

## 4. Unsure

- **Row 1, class.** Coded code (an interval reading that is not an enclosure). Both reports frame the fix partly as wording, so doc or claim is defensible. Bilateral MINOR either way; no tally change.
- **Row 9, class.** A tags it NOTE and STYLE; coded code because it is a silent fallback against the fail-loud contract. Style is defensible. No tally change.
- **Row 11, class.** B's measured width regression is code; its headline also corrects the PR's "1.6× tighter" claim, so doc or claim is defensible. NOTE; no tally change.
- **Row 3, A's z = 0 remark.** Counted apart, it is unilateral A, NOTE, test gap, I. No tally change.
- **Row 5, A's `Unimplemented` omission.** Counted apart, it is unilateral A, NOTE, doc or claim, I. No tally change.
- **Row 18.** A states the opposite (the text conforms with `.anchor`), so B's finding is coded unilateral, as in the example's "claim held" rows.
- **Fair pair.** Both reviews ran to completion; each reports single runs cut short by time limits, out-of-memory kills or disk (A: the `props::` sweep at two ε, the drum row; B: the sweep part of M12, M13, the drum row). Read as truncated runs inside complete reviews, not interrupted reviews. With no MAJORs, this changes nothing.
