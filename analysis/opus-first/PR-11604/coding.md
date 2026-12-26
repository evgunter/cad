# Blind coding of reviews A and B

Read: `A.md`, `B.md`, `brief.md`, nothing else. "Demonstrated" means what the reports say was executed; I re-ran nothing.
Overall: A 0 MAJOR, 5 MINOR, 7 NOTE, 8 style. B 1 MAJOR, 5 MINOR, 6 NOTE, 9 style. Both APPROVE-WITH-FIXES.

## 1. Findings

A finding whose parts code differently is split into rows (A's M2 and M4).

| # | Finding | A | B | Code | Class | Demonstrated |
|---|---|---|---|---|---|---|
| 1 | At `Interval`, Booleans of equal crossing rods that build on main refuse here, with point inputs at 0.1 and 0.05 rad; cause for those is the *short* bisector ellipse being held on its arc | not raised | MAJOR 1 | **UNILATERAL B (doubtful, see 2 and 5)** | code | yes: both trees, 240 poses, attribution build |
| 2 | `Interval` enclosures of the bisector pair are wider than main's, and the PR does not say so | M2 second half, MINOR (long ellipse, about 3 to 6 times) | inside MAJOR 1 and claim 4 (short ellipse, about 350 times at 1e-2 rad) | BILATERAL (MINOR against part of a MAJOR) | code | yes, both |
| 3 | The certified volume pad of a filleted body with an oblique end is up to 3.9 times wider at `f64` | M2 first half, MINOR | not raised (reports volumes as on main; lists the `Interval` build of such a body as unchecked) | UNILATERAL A | code | yes: both trees |
| 4 | The plan's size limit is passed by these conics, and the body is silent | M1, MINOR | MINOR 1 | BILATERAL, same severity | contract-API | yes, both |
| 5 | The lint is silent in a function that already carries an `expect` for another listed path | M3, MINOR | not raised (claim 5 "held for the named doors") | UNILATERAL A | code (enforcement) | yes: planted |
| 6 | The `expect` reason at `certify.rs:2559-2562` cites a debt nobody owes and a row that will close | M4 first bullet, MINOR | MINOR 4 | BILATERAL, same severity | doc-only | no, both by inspection |
| 7 | Other tracker rows left stale (no-caller row, datum row, three citations of `tilted_section_anchor`, the two-reaches row) | M4 other bullets, MINOR | not raised | UNILATERAL A | doc-only | no |
| 8 | No test goes red when the far crossing's rounded coordinates are used | M5, MINOR | MINOR 3 | BILATERAL, same severity | test-gap | yes, both: same fault planted |
| 9 | The kernel's STEP import refuses a body this PR lets build (semi-axis 4e6 and 6.7e6 m) | not raised (says exported, not re-imported) | MINOR 2 | UNILATERAL B | code | yes: round trip |
| 10 | The `band` row's figure (6e7 m, 7e-9 m) is about ten times too high | N2, NOTE | MINOR 5 | BILATERAL (B one step higher) | doc-only | yes, both (body builds) |
| 11 | The new end-face row stands down at ε 1e-6 and at the least ε | N1, NOTE | not raised (ε other than 1e-9 unchecked) | UNILATERAL A | test-gap | no: "by arithmetic, not run" |
| 12 | The doc of `CommonPerpendicular::along` overstates its accuracy | N3, NOTE | not raised | UNILATERAL A | doc-only | no |
| 13 | The body does not name the planar turn's mitre as a consumer of the pair | N4, NOTE | not raised | UNILATERAL A | claim-only | no |
| 14 | Meshing a body with a far section does not finish or refuses; predates the PR | N5, NOTE | NOTE 2 | BILATERAL, same severity | code | yes, both |
| 15 | A wrong `Dual` tangent where the cut passes through a far corner; predates the PR | N6, NOTE | not raised (reports `through` tangents good at 30 poses) | UNILATERAL A | code | yes: central differences, both trees |
| 16 | The gate has not run on this head | N7, NOTE | only under "did not check", not as a finding | UNILATERAL A (slight doubt) | claim-only | no (CI status read) |
| 17 | Past the last size that builds, the refusal's text blames the kernel, where main named the limit | not raised (M1 lists the refusal kinds, not the wording) | NOTE 1 | UNILATERAL B (slight doubt) | contract-API | yes |
| 18 | `TiltedSection`'s public doors trust unchecked inputs | style 1, "matters most" | NOTE 3 | BILATERAL (style against NOTE) | contract-API | no |
| 19 | "Every circle's centre lies on the axis" is false of a torus's tube circles | not raised | NOTE 4 | UNILATERAL B | claim-only | no |
| 20 | A debug assertion fires at 1e-8 to 2e-8 rad on radius 20; on main too | not raised | NOTE 5 | UNILATERAL B | code | yes: both trees |
| 21 | Four new rows, not three | not raised (names the fourth row without the correction) | NOTE 6 | UNILATERAL B | claim-only | no (a count) |

### Style points

| # | Point | A | B | Code | Class | Demonstrated |
|---|---|---|---|---|---|---|
| S1 | The certifying row reads one frame only and its doc says more | style 2, "matters most" | not raised | UNILATERAL A | test-gap | no |
| S2 | Two `unreachable!`s on one fact | style 3 | style 5 | BILATERAL | code | no |
| S3 | `Crossing` holds `foot`, `pivot` and `along`, one redundant | style 4 | not raised | UNILATERAL A | contract-API | no |
| S4 | Comments still place the ellipse about the spine's crossing (`EndCurve::Round` in both; other sites differ) | style 5 | style 1, "matters most" | BILATERAL | doc-only | no |
| S5 | Low floors on visited poses (`held >= 6` in both; the second example differs) | style 6 | style 7 | BILATERAL | test-gap | no |
| S6 | Two doc lines not re-wrapped (`battery.rs`, `cylinders.rs`) | style 7 | style 9 | BILATERAL | doc-only | no |
| S7 | The placement argument is told four times; `level_with`'s doc is too long | style 8 | not raised | UNILATERAL A | doc-only | no |
| S8 | `level_with`'s "of order one" is false for the short ellipse | not raised | style 2, "matters most" (also in MAJOR 1) | UNILATERAL B | doc-only | no, as a doc point |
| S9 | One rule for two ellipses that want different ones | not raised | style 3 | UNILATERAL B (same defect as row 1) | code | through row 1 |
| S10 | The short way round is worked out twice | not raised | style 4 | UNILATERAL B | code | no |
| S11 | `reach` names three things | not raised | style 6 | UNILATERAL B | code | no |
| S12 | Only prose says when to use `at_tilt` and when `new` | not raised | style 8 | UNILATERAL B | contract-API | no |

## 2. Tally

There is one MAJOR in the pair, so one candidate: row 1.

| Test | Result |
|---|---|
| (a) unilateral and MAJOR | MAJOR: yes. Unilateral: yes by my choice, doubtful |
| (b) class | code: yes |
| (c) deduplicated | yes; S8 and S9 are the same defect and add nothing |
| (d) executed | yes: `intersect` and `union` build on main and refuse on head, with a source probe |
| (e) fair pair | yes as far as the reports show. Both have all requested sections. A stopped one meshing probe and B had one killed; neither bears on row 1 |

**Tally: 1, for B. For A: 0.**

**The shared cause, stated.** Row 1 and A's M2 both come from holding the bisector pair on its arc, which widens `Interval` enclosures. A claims a looser but sound answer; B claims lost builds.

Why UNILATERAL:
- A never mentions a refusal at `Interval`, nor the short ellipse. A read `e1`, which A calls the long ellipse.
- The mechanisms reported differ: a steady factor of about 6 on the long one, against a slide growing as `1/φ²` on the short one.
- B's attribution build changed only the short ellipse, and every lost point-input pose built again. So what A measured does not by itself explain the headline scenario.
- A's M2 asks for disclosure. Acting on it would leave the lost builds in place.

Why it could be BILATERAL: A did raise, at MINOR, that the same function's `Interval` enclosures got wider on ordinary poses without disclosure, and B's MAJOR contains that. If "it" means the widening and not the lost builds, row 1 merges into row 2 as a severity difference, and **the tally becomes 0 to 0**.

## 3. Counts

Unilateral, style apart (rows; A's M2 and M4 are each unilateral in part only, M3 wholly):

| | MAJOR | MINOR | NOTE | Total | Demonstrated |
|---|---|---|---|---|---|
| A only | 0 | 3 (rows 3, 5, 7) | 5 (11, 12, 13, 15, 16) | 8 | 3 (3, 5, 15) |
| B only | 1 (1) | 1 (9) | 4 (17, 19, 20, 21) | 6 | 4 (1, 9, 17, 20) |

Bilateral, style apart: 7 rows (2, 4, 6, 8, 10, 14, 18), of which 5 demonstrated by both (all but 6 and 18). Severity differs on 2, 10 and 18.
Style: bilateral 4 (S2, S4, S5, S6); A only 3 (S1, S3, S7); B only 5 (S8 to S12). None demonstrated in its own right.

## 4. Claims answered differently

- **Claim 4 (enclosures and tangents): the clear difference.** A: "held, but wider". B: "sound, but falsified as 'hold' in use". A read containment and widths of the long ellipse and the pad of filleted bodies, and ran its Boolean comparison (168) without reporting any at `Interval`. B ran 20,790 containment reads and also 240 `Interval` Boolean poses on both trees. On `Dual`, A found a wrong tangent at a far corner (row 15); B found none there, and reports a fast anchor slide near parallel.
- **Claim 5 (closed in code): same word, different reach.** A: "held today, overclaimed", by planting a call inside a function that already has an `expect`. B: "held for the named doors", by planting a direct call, a function value and a macro. The plants do not contradict each other.
- **Claim 3 (moved zero): both held.** A planted faults in the node and the arc's sense; B did not plant the node fault, and sent 48 ordinary cuts through STEP. B's far-size import refusal is reported apart, as MINOR 2.
- **Claim 7: same answer** (falsified as stated, no wrong body found). B adds the importer to the readers that stop.
- **Claims 1, 2, 6, 8, 9: same answer.** On 9, both found the same gap. B corrects the count of new rows.

## 5. Doubts

1. Row 1 decides the whole tally; see section 2. I hold UNILATERAL with moderate confidence only.
2. Splitting M2 into rows 2 and 3, and separating row 2 from row 1, is my doing. Unsplit, M2 against MAJOR 1 would most naturally read BILATERAL.
3. Of the 29 lost poses, 14 did not come back in B's attribution build. The long ellipse, which A did measure, may account for some of them; B does not say.
4. B marks the exact mechanism "likely", and did not find which reading raises the refusal. The regression itself is marked sure.
5. Rows 16 and 17: the other review touches the subject without raising the point. Counting a touch as a mention would make both BILATERAL. Neither affects the tally.
6. Row 18 crosses the style line (A style, B NOTE). I counted it once, outside style.
7. The class of row 5 could be test-gap, and that of row 17 code. Neither affects the tally.
