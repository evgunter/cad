# Blind coding: reviews A and B

Judged from the text of A.md and B.md alone. "A1" is A's finding 1; "A c7" is A's claim 7; "A Q2" is a Style item. DEM = DEMONSTRATED, INSP = BY-INSPECTION; "unmarked" means that the reviewer gave no such mark (Style and claim remarks carry none).

## 1. Correspondence table

| # | Short name | A | B | Lateral | Severity divergence | Class | DEM / INSP |
|---|---|---|---|---|---|---|---|
| 1 | Several-loops arm of `latitude_window` / `poles_held` held by no row | A1, MINOR (also c2, c11, spec deviation) | B3, MINOR | BILATERAL | none | test-gap | A DEM, B DEM |
| 2 | Radius of the no-pole azimuth slack unpinned (equator `r` survives) | A2, MINOR | B4 bullet 3, first half, MINOR | BILATERAL | none | test-gap | A DEM (whole topo and sweep fast sets), B DEM (filtered run only) |
| 3 | Spindle's missing azimuth has no open tracker row | A4, MINOR (also c10) | B6, MINOR (also c10, spec deviation) | BILATERAL | none | doc-or-claim-only | A INSP, B INSP |
| 4 | Ball beside a lemon: typed refusal becomes `ClassificationInvariant` (`ops.rs:7966`) | none (c8 "Not falsified; not re-run") | B1, MAJOR (also c8) | UNILATERAL-B | - | code | B DEM |
| 5 | Other boolean outcomes moved, undisclosed and with no row | none | B2, MINOR (also c8, spec deviation) | UNILATERAL-B | - | doc-or-claim-only (see doubts) | B DEM |
| 6 | Open rows that lean on "no boolean takes a spindle" may be out of date | none | B2 last bullet, MINOR | UNILATERAL-B | - | doc-or-claim-only | B2 is marked DEM; this part is read, not executed |
| 7 | Last loop read as the outer one: only a slow row goes red | none (see doubts) | B4 bullet 1, MINOR | UNILATERAL-B | - | test-gap | B DEM |
| 8 | "Sums to 0, area not positive" read as "neither pole": no sphere row goes red | none | B4 bullet 2, MINOR | UNILATERAL-B | - | test-gap | B DEM |
| 9 | Area's slack dropped: nothing goes red | none | B4 bullet 3, second half, MINOR | UNILATERAL-B | - | test-gap | B DEM (filtered run only) |
| 10 | `ChartWindow::poles` doc false for a spindle (`cover.rs:1726`) | none | B5, MINOR | UNILATERAL-B | - | doc-or-claim-only | B INSP |
| 11 | `on_sheet`'s refusal has no row | A3, NOTE | none | UNILATERAL-A | - | test-gap | A DEM |
| 12 | Embedding walk (`clearance::window_of`) and torus arm changed, under-disclosed | A5, NOTE (also spec deviation, silent) | none | UNILATERAL-A | - | doc-or-claim-only | A INSP |
| 13 | Face with a null strut at a pole now reads its whole ball | A6, NOTE (also spec deviation, silent) | none | UNILATERAL-A | - | code (sound, looser) | A INSP |
| 14 | Cut faces never read at `Interval` | A7, NOTE | none | UNILATERAL-A | - | test-gap | unmarked |
| 15 | More non-finite tangents at `Dual64` | none (c9 "Duals not executed") | B7, NOTE (also c9) | UNILATERAL-B | - | code | B DEM (effect unsure) |
| 16 | Open tracker rows still name deleted code as live | none; A Q4 asserts otherwise | B8, NOTE (also c10) | UNILATERAL-B | - | doc-or-claim-only | B INSP |
| 17 | Rowless faces lose their window (the 329 reads): accepted as filed | c7 and spec deviation, claim remark | c7 and spec deviation, claim remark | BILATERAL | none | code (disclosed looseness) | both unmeasured |
| 18 | Partial revolve's closing merge could escalate on a looser cover | c7, claim remark | none | UNILATERAL-A | - | code (conjecture) | A by reading |
| 19 | Cylinder and cone arms read no window (disclosed) | spec deviation, claim remark | spec deviation, claim remark | BILATERAL | none | contract-API | unmarked |
| 20 | That cylinder / cone departure has no follow-up filed; "the one door" doc overstates | spec deviation; Q5/Q6 `:2246`, style | none | UNILATERAL-A | - | doc-or-claim-only | unmarked |
| 21 | Band premise now carries spheres and spindles (disclosed) | c6 and spec deviation, claim remark | c6 and spec deviation, claim remark | BILATERAL | none | contract-API | A unmarked, B INSP in part |
| 22 | Tilted cut across the seam still reads the ball (disclosed) | spec deviation, claim remark | spec deviation, claim remark | BILATERAL | none | code (disclosed looseness) | unmarked |
| 23 | `sphere-window-re-reads-the-loop-on-every-reach` closed while readers still re-read, no open row | none | c10, claim remark | UNILATERAL-B | - | doc-or-claim-only | unmarked |
| 24 | "Whole turn" recognised in several places | Q1, style | Q7 (!), style | BILATERAL | none (B ranks it in its top three) | code (structure) | unmarked |
| 25 | A pole is "reached" by two rules feeding one `poles` field | Q1, style | Q1 (!), style | BILATERAL | none (B top three) | contract-API | unmarked |
| 26 | Two folds of a loop's latitudes | Q1, style (unsure) | Q1 (!) and rubric, style | BILATERAL | none (B top three) | code (structure) | unmarked |
| 27 | Proof on `PeriodicChartWindow` spread away from the mechanism | Q2, style | Q2 (!), style | BILATERAL | none (B top three) | doc-or-claim-only | unmarked |
| 28 | `open_loop`'s several-loop handling unreachable from production | Q2, style | Q2/Q3, style | BILATERAL | none | code (structure) | unmarked |
| 29 | Stale torus-only wording (`face_window_steps`; B adds `:1849`, `boxes.rs:2100`) | Q5, style | Q4, style | BILATERAL | none | doc-or-claim-only | unmarked |
| 30 | Cost and differential figures predate the merges; nothing re-takes them | Q6, style | Q6, style | BILATERAL | none | doc-or-claim-only | unmarked |
| 31 | `poles_held` / `signed_area` is a fourth reader of pole or side | Q1 (top), style | none | UNILATERAL-A | - | code (structure) | unmarked |
| 32 | "`u` takes the caps too" held by prose; two readers honour it differently | Q2/Q7 (top), style | none | UNILATERAL-A | - | contract-API | unmarked |
| 33 | Torus several-loop rows may share the gap of line 1 | Q3 (top), style | none | UNILATERAL-A | - | test-gap | unmarked |
| 34 | Fixture's `0.25·|end − pole|` allowance fitted to its 18 points | Q3 and c5, style | none | UNILATERAL-A | - | test-gap | unmarked; a measured value is given |
| 35 | `samples` could thin to edge points and still pass | Q3, style | none | UNILATERAL-A | - | test-gap | unmarked |
| 36 | Doc on ending `v` past each pole does not say why `window_cover` may skip it | Q5, style | none | UNILATERAL-A | - | doc-or-claim-only | unmarked |
| 37 | `poles` zipped with zones by array order | Q7, style | none | UNILATERAL-A | - | code (structure) | unmarked |
| 38 | `cover.rs` size; a module is suggested | Q8, style | none | UNILATERAL-A | - | code (structure) | unmarked |
| 39 | `finish` infers "sphere" from `u` and `ends` together | none | Q5, style | UNILATERAL-B | - | contract-API | unmarked |
| 40 | `signed_area` can run twice | none | Q7, style | UNILATERAL-B | - | code | unmarked |
| 41 | Unwrapped doc lines | none | Q2, style | UNILATERAL-B | - | doc-or-claim-only | unmarked |

Counts: 41 lines; 14 BILATERAL (1-3, 17, 19, 21, 22, 24-30), 14 UNILATERAL-A (11-14, 18, 20, 31-38), 13 UNILATERAL-B (4-10, 15, 16, 23, 39-41). Four of the bilateral lines (17, 19, 21, 22) are departures that the author disclosed and both reviews list. No bilateral line diverges in severity.

## 2. Tally

A raised no MAJOR ("**MAJOR:** none"). B raised one, so there is one candidate.

**Candidate: line 4 (B1), ball beside a lemon reports a kernel fault.**
- (a) Unilateral and MAJOR: **met.** B marks it MAJOR. A does not raise it at any severity; A c8 says "Not falsified; not re-run" and "I ran no main-against-head differential".
- (b) Class is code, test-gap or contract-API: **met (code).** Valid input returns an invariant-fault variant from a named source arm where it returned a typed refusal. The false "no verdict moved" claim is a consequence, not the whole finding.
- (c) After dedup: **met.** One defect, one line. B c8 and part of the spec-deviation entry are the same defect; line 5 is kept apart and is MINOR.
- (d) Demonstrated by execution: **met.** Base and head outcomes are tabulated by distance, 33 of 847 random outcomes moved to this fault, and a repro is named.
- **Enters.**

**Tally size: 1** (line 4, UNILATERAL-B).

## 3. Unilateral MINORs

- **A only:** none. A's three MINORs (A1, A2, A4) are all bilateral.
- **B only (6 lines, from B2, B4 and B5):** 5, other outcomes moved undisclosed; 6, open rows leaning on "no boolean takes a spindle"; 7, last loop as outer caught only by a slow row; 8, area-not-positive case has no sphere row; 9, area's slack unpinned; 10, `ChartWindow::poles` doc false.

## 4. Contradictions

1. **Whether tracker rows cite deleted code as live** (line 16).
   - A Q4, sure: "No source or design page still cites the deleted names as live. `work/` rows keep them as dated history, and the audit's F26 is restated."
   - B8, sure: "Open rows still name deleted code as live", naming two rows and about 20 more not read one by one.
   - The conflict is on the `work/` half only. B does not dispute the source and design-page half.
2. **Claim 8, no verdict moves** (lines 4 and 5). The outcomes differ, but it is not a flat contradiction, because A says that it did not test the claim.
   - A c8: "Not falsified; not re-run. It follows from claim 1 for parted pairs. I ran no main-against-head differential."
   - B c8: "No verdict moves: broken (findings 1 and 2)."
   - A's middle sentence is an inference that B's table contradicts at the level of operation outcomes. B agrees on the narrower half: "every pair newly called apart was apart".

Not contradictions: the topo fast-set counts agree (A 5751; B 5,334 plus 417). The sweep counts differ (A 3024, B 3,047), with no explanation in either text and nothing resting on it.

## 5. Doubts

- **Line 4, defect older than the change.** B says "The defect is older than the PR", and that the change exposes it at closer distances. I coded it as code, since the behaviour at head is wrong and was executed. Read instead as only a false PR-body claim (B offers "a filed row plus a corrected PR body" as one discharge), it would fail (b) and the tally would be empty. I think that reading weaker, since the faulty arm is itself the defect.
- **Lines 4 and 5, one or two.** Both come from the tighter spindle box moving outcomes. I kept them apart because line 4 is a wrong error variant, while line 5 is mostly gains and other refusals left undisclosed. Merged, the tally is unchanged.
- **Line 5, class.** It could be code, since outcomes did change. B's complaint is disclosure and missing rows, so I used doc-or-claim-only. It is MINOR, so the tally is unaffected.
- **Line 7, unilateral.** A's rubric notes "the broad rows in the slow set" and A c11 says "the fast rows are not enough", which is the general form. A names neither this mutant nor the outer-loop choice, and cites findings 1 to 3 for c11. A looser reading makes it bilateral, MINOR against claim remark.
- **Line 3, class.** A missing tracker row is coded doc-or-claim-only. The underlying looseness (a wedge covering all the way round) is code, but both treat it as disclosed and object to the filing.
- **Line 10 against line 25.** B5 (a false field doc) and the "one field, two meanings" style item share a field. I kept them apart, since the doc can be corrected without unifying the rules. Merged, B5 becomes bilateral, MINOR against style.
- **Lines 26 and 31.** A's "fourth reader of pole or side" and B's "second fold of latitudes" are both about parallel readings. I matched B's to A's separate two-folds item, and left line 31 unilateral.
- **Line 33** could be folded into line 1 as the same class of gap. I kept it apart because it concerns other rows and is a suggestion to look.
- **Lines 17, 19, 21, 22** are disclosed departures, not defects. Leaving them out gives 10 bilateral lines of 37.
- **Line 14** carries no mark from A; it is a statement about what the rows run.
