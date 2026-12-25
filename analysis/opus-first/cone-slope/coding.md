# Blind coding of reviews A and B

I read only `A.md` and `B.md`, in full. DEMONSTRATED and BY-INSPECTION are each author's own claim; I re-ran nothing. Where an author gave no evidence label, I say so. Style findings are BY-INSPECTION unless noted.

Verdicts: A is APPROVE-WITH-FIXES, with no MAJOR. B is NOT-MERGEABLE-AS-IS, with one MAJOR.

## Bilateral findings (14)

| # | Finding | A ref | A severity | A evidence | B ref | B severity | B evidence | Class |
|---|---|---|---|---|---|---|---|---|
| 1 | The `Dual` derivative of the slope's sine cancels on flat cones; its row tries only k = 0.2, 1, 7.5 | 1; Style Q3 | MINOR | DEMONSTRATED | 4 | MINOR | DEMONSTRATED | code |
| 2 | Readers underflow or overflow below the `2^511` ceiling (`cosine_squares_less`, `cosine_less`, `conic_cone_form`) | 2a, 2b; Style Q2 (`FLAT` argument), Q6 | MINOR | DEMONSTRATED | 9 | NOTE | DEMONSTRATED for the cosine comparisons; BY-INSPECTION for `conic_cone_form` | contract (A), code (B) |
| 3 | Past `2^±500` the `Interval` pair is loose, and the docs that promise a positive cosine and a tight width are untrue there | 2c; 6 (`real.rs:1079` range, `cone_slope.rs:28`) | MINOR (2c), NOTE (6) | DEMONSTRATED (2c), BY-INSPECTION (6) | 10 | NOTE | DEMONSTRATED | contract (A), docs (B) |
| 4 | A slope of about 1e16 or more exports as the `f64` π/2, which import refuses | 3; Style Q6 | MINOR | DEMONSTRATED | 12, last bullet | NOTE | DEMONSTRATED (label on the whole finding) | code |
| 5 | The angle door refuses enclosures that the old mint held, which the PR body does not say; one reaching below −π/2 is told the wrong end | 4; Style Q7 (one refusal, two causes) | NOTE | DEMONSTRATED | 11 | NOTE | DEMONSTRATED | contract |
| 6 | The tied starts in `clearance.rs:4822` have no row | 5, last bullet | MINOR | BY-INSPECTION for this item (none of A's listed mutants is on it, and `topo` was not run) | 7 | MINOR | DEMONSTRATED in part (one mutant, 261 of 261 green) | test gap |
| 7 | `flat_cone_harmonic_images.rs:195` says `28·u`; the constant is 26 | 6, first bullet | NOTE | BY-INSPECTION | 5 | MINOR | BY-INSPECTION | docs |
| 8 | The re-read ellipse pin at `export.rs:729` moved away from the truth | 7 | NOTE | DEMONSTRATED | 2 | MINOR | DEMONSTRATED | test pin (coded as test gap) |
| 9 | The cone-pair search compares apertures through `tan(atan(k))`, so an equality can miss | 8 | NOTE | BY-INSPECTION, plus a measured rate | 13 | NOTE | BY-INSPECTION | test gap (test code) |
| 10 | `Interval::cone_foot` is 0/0 at the apex; both say it predates the change | 9 | NOTE | DEMONSTRATED | 14 | NOTE | no label given | code |
| 11 | The double-double `slope_sin_cos` is written twice (kernel and conic oracle), with nothing saying why | Style Q1 ★ | STYLE | BY-INSPECTION | Style | STYLE | BY-INSPECTION | style |
| 12 | Fixtures that hold a ratio go through `fixture_half_angle(….atan())` | Style Q1; Deviations | STYLE | BY-INSPECTION | Style | STYLE | BY-INSPECTION | style |
| 13 | `estimate_cone` keeps a `Result` that never errs | Style Q5 | STYLE | BY-INSPECTION | Style | STYLE | BY-INSPECTION | style |
| 14 | `a_turned_spindle_body_stays_finished` skips turned images below ε = 3e-12 | Style Q3 (A says nothing more is owed) | STYLE | BY-INSPECTION | Deviations | no severity (B adds that the PR body omits it) | BY-INSPECTION | style |

Of these, 1 to 10 are numbered findings on both sides. Severities differ on five: A is higher on 2, 3 and 4, and B is higher on 7 and 8.

## A's unilateral findings

| Finding | A ref | Severity | Class | Evidence |
|---|---|---|---|---|
| Four mutants survive the suites A ran (`sine_from`, `running_cos`, `one_sheet_radius`, `ConeOffset::shift`), and the comparison helpers have no rows beside the type. A did not run `topo` or `sweep`, so it says "unpinned where I looked" | 5; Style Q7 ★ | MINOR | test gap | DEMONSTRATED |
| Other stale or inexact sentences: `enclose.rs:619`, `carrier_resolution.rs:247`, "monotone in \|k\|" in `real.rs`, "positive and finite" in `surfaces.rs:178` and `DESIGN.md:236` | 6, remainder | NOTE | docs | BY-INSPECTION |
| `∞` is refused under different classes at `f64` and `Interval` | 10 | NOTE | contract | DEMONSTRATED |
| Gated suites do not name the pair's new home | Style Q4 ★ | STYLE | style | BY-INSPECTION |
| The invariant at `enclose.rs:618-620` is held by a comment | Style Q2 | STYLE | style | BY-INSPECTION |
| Loose match on "session box" in `revolve_errors.rs` | Style Q3 | STYLE | style | BY-INSPECTION |
| "The one mint" has seven doors | Style Q5 | STYLE | style | BY-INSPECTION |
| The "2,400 frustums" count in the PR body has no guard | Style Q6 | STYLE | style | BY-INSPECTION |
| `sin()` and `cos()` each compute both quotients; `Interval` does repeated work | Style Q7 | STYLE | style | BY-INSPECTION (not measured) |
| The lean's new candidate may seek the wrong ruling on a bore | Style Q7 | STYLE | style (it reads as a possible code defect, but A filed it as style, "unsure") | BY-INSPECTION |

## B's unilateral findings

| Finding | B ref | Severity | Class | Evidence |
|---|---|---|---|---|
| `Axial::cone` at `line_incidence.rs:182` takes the sine and cosine of the slope as if it were the angle, so chords up to centimetres off a cone read as on it | 1; Style ★ (a slope leaves its type as a bare number); claims 1 and 2 | MAJOR | code | DEMONSTRATED |
| `WallSlope`'s doc and the PR body misstate the run needed to reach the ceiling ("about 1e154") | 3 | MINOR | docs and contract | DEMONSTRATED |
| The rounding argument in `pair_bound` (`intersect.rs:3363`) rests on a premise that is no longer true | 6 | MINOR | docs | BY-INSPECTION |
| The `on_face_stations` doc still says "one station more" | 8 | NOTE | docs | BY-INSPECTION |
| STEP angles creep over repeated round trips (230 of 400,000 move on the second; 32 ulps at worst after 50) | 12, except its last bullet | NOTE | code (B gives no class) | DEMONSTRATED |
| The cone residual has two arithmetics (`implicit.rs:131` and `:139`) | Style ★ | STYLE | style | BY-INSPECTION |
| `cos²α` has several spellings | Style | STYLE | style | BY-INSPECTION |
| Stale "stored angle" prose in `pose.rs:570` and `projected.rs:2125, 2168` | Style | STYLE | style | BY-INSPECTION |
| `running_cos` and three other `re-pose` marks have no tracker row that B saw | Style | STYLE | style | BY-INSPECTION |
| Long or broken doc lines | Style | STYLE | style | BY-INSPECTION |

**Where A touched the same ground without raising the finding:**
- **B1:** A's claim 2 says "Held, by inspection", and lists "every `.get()` followed by trig" among what it checked. That is a contrary conclusion, not a mention of the defect, so B1 stays unilateral.
- **B12, creep:** A's claim 9 reports no movement on a second trip in its 8,999-angle sample. It does not raise drift.
- **B3:** A says only that the session box holds revolve under about 1.5e15. It does not mention the doc's `1e154`. The two reviews' accounts of what revolve can reach look hard to reconcile, and I did not settle which is right.

## Tally

**One finding enters: B1, the slope taken for an angle in `line_incidence.rs:182`.**
- **Unilateral:** A never raises it, and its claim 2 says the opposite.
- **MAJOR:** by B's label.
- **Class:** code.
- **Deduplicated:** B's starred style finding on bare slopes is the same class, and B names it as such inside finding 1. Both count once.
- **Demonstrated by execution:** chord counts on the head against a merge-base build, a wrong `Recorded` certificate that main refuses, and two rows that are red at the head and green with the one-line fix.
- **B's own limit:** it found no end-to-end wrong body.

Nothing enters from A, which raised no MAJOR.

## Counts of unilateral findings

| Direction | MAJOR (demonstrated) | MINOR (demonstrated) | NOTE (demonstrated) | STYLE (demonstrated) |
|---|---|---|---|---|
| A only | 0 (0) | 1 (1) | 2 (1) | 7 (0) |
| B only | 1 (1) | 2 (1) | 2 (1) | 5 (0) |

**Coding choices that move these counts:**
- A6 and B12 are each split into a bilateral part and a unilateral part.
- The rest of A6 counts as one NOTE, although it names several sentences.
- Counting B's bare-slope style finding apart from B1 would make B's style count 6.
- Counting A's starred "helpers unrowed" style finding apart from A5 would make A's style count 8.
- A6's remainder and B's "stored angle" prose are the same kind of defect at different places. I kept them unilateral on each side; merging them as one class would lower A's NOTE count and B's style count by one each.

**Not counted, because they appear only as remarks in the claims sections:** A's note that a containment assertion was loosened to `4ε` at `cone_shape.rs:1085`, and B's note that `lean.rs:410` still forms the slope as `sin/cos`.

## What each did that the other did not

A went deeper on the new type and its numerics: 22 runtime-switched mutants, of which four survived, high-precision checks of thousands of slopes, boxes and cone feet, a run showing `conic_cone_form` go non-finite where B only read it, and the gating of CI suites. B followed the slope out to its consumers and ran them against a merge-base build, which is how it found the one reader still treating the slope as an angle. A had passed that same question by inspection. B also ran the tied-starts mutant in `topo` that A left unrun, iterated the STEP round trip to 50 trips, built inputs that contradict the documented `1e154` reach, and checked whether the reasoning in comments still held after the last commits. Each left gaps it stated: A did not run the `topo`, `sweep`, STEP, mesh or Python suites. B did not run the full suites, the STEP corpus, the Python build or the author's named mutants, and it barely compared booleans.
