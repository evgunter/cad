# Blind coding: PR 10371 at `d16c60b0382`, reviews A and B

Rules: `docs/DUAL-REVIEW-PROTOCOL.md` items 6 and 7. The coder read A.md, B.md, those two items and the code at the commit. "Dem." = demonstrated by execution, as the reviewer reports it; "insp." = found by reading. The coder re-ran nothing. "Coder read" marks what the coder checked in the source.

Verdicts: A APPROVE-WITH-FIXES (1 MAJOR, 4 MINOR); B NOT-MERGEABLE-AS-IS (1 MAJOR, 5 MINOR).

## 1. Findings

### MAJOR and MINOR in at least one report

| # | Finding | A | B | Coding | Class | A how | B how | Divergence |
|---|---|---|---|---|---|---|---|---|
| F1 | `Read::curvature_near` takes the whole-carrier floor whenever it is proved positive, however small, so wide crossings on a nearly-stopping spline now refuse on `TouchSpread`; the base answered them. Unlisted in the PR's moved outcomes | MAJOR | - | UNILATERAL-A | code | Dem. (probe table, hold-removed mutant, cure tried) | - | n/a |
| F2 | `walk::placed` returns the refused meeting inside `MeetRefusal.found`, documented as meetings decided before the refusal; the census (`curved.rs`) reads it as an answer, so the unheld point still reaches `Declared::confine`. Includes B's Style Q5 | - | MAJOR | UNILATERAL-B | code / contract-API | - | Dem. (`interior_meeting` on the PR's touch: points 1.12, 3.50, 11.20 zeros apart, no errors) | n/a |
| F3 | The crease row names a shape no finished body's edge can have; reach and priority overstated | MINOR | MINOR | BILATERAL | doc / claim | insp. | insp. (12 existing import tests run) | none |
| F4 | Neither curvature term of the bound (`G·K/μ`, `K·ρ/√2`) is pinned; the grid test does not exercise them. Includes A Style 9 and B Style Q3 on that test | MINOR | MINOR | BILATERAL | test-gap | Dem. (surviving mutants F, G) | Dem. (surviving mutants, and a pose that would kill one) | none |
| F5 | `beside` divides by `μ` before its sign is decided, against `[simple.conditioned]`. A adds `reach / half` in `curvature_near` | MINOR | MINOR | BILATERAL | code | insp. | Dem. (exact touch, `0/0` margin) | none |
| F6 | `curvature_near` records an undecided speed reading as superseded, yet the refusal on `Meter` can rest on it, with no escalation | MINOR | NOTE | BILATERAL (judgement, below) | code | insp. | insp. ("not reached") | A higher |
| F7 | "Two readings ... lie within the zero band of each other" is wrong for reported points: two operand orders add the gap. B adds the `AtEnd` case, which A's claim 2 lists as not settled | NOTE | MINOR | BILATERAL | doc / claim | insp. | Dem. (1.13 zeros; 5.00 zeros at an end) | B higher |
| F8 | `ring_path::spline_crossings`: a meeting whose spread is in the gap now returns an error where it read `Ok(None)`; unlisted | - | MINOR | UNILATERAL-B | code / claim | - | insp. | n/a |

### NOTE and Style

| # | Finding | A | B | Coding | Class | A how | B how |
|---|---|---|---|---|---|---|---|
| F9 | Hosted CI ran no suite at this head; `gate ok` is green over skips | NOTE | unranked (gate section; listed as undisclosed) | BILATERAL | claim | check-runs read | check-runs read |
| F10 | `TouchSpread` has no row in `docs/predicate-dimension-audit.md` | Style 7 | NOTE | BILATERAL | doc | insp. | insp. |
| F11 | `TouchSpread`'s words speak of a touch, and it now refuses crossings | Style 2 | Style | BILATERAL | doc | insp. | insp. |
| F12 | `2e` has several unconnected spellings (`placed`, `arc_level`) | Style 4 | Style | BILATERAL | structure | insp. | insp. |
| F13 | The long proof's premises are not enforced by the code (weak match: A stresses length and "within `e`", B the three bare scalars) | Style 6 | Style | BILATERAL | structure | insp. | insp. |
| F14 | `spread_held(Option<T>)` (weak match: A says `None` conflates two refusals, B says it burdens three callers for one) | Style 3 | Style | BILATERAL | structure | insp. | insp. |
| F15 | A spline span collapsed to a point reads curvature bound 0 | NOTE | - | UNILATERAL-A | code | Dem. | - |
| F16 | `eta = 0.1` at ε = 1e-6 refuses `Exhausted`, not this PR's | NOTE | - | UNILATERAL-A | code (pre-existing) | Dem. | - |
| F17 | Two `curvature_near`s for one question; the conic one in the walk is loose | Style 1 | - | UNILATERAL-A | structure | insp. | - |
| F18 | `placed` lives in `walk.rs` but also serves a closed-form pose | Style 5 | - | UNILATERAL-A | structure | insp. | - |
| F19 | `curvature_near`'s doc is longer than its body; first paragraph covers one branch | Style 8 | - | UNILATERAL-A | doc | insp. | - |
| F20 | The crease-window test's `bound < 10 × truth` has no stated reason | Style 10 | - | UNILATERAL-A | test | insp. | - |
| F21 | `placed_rows.rs` module doc "read as before" | Style 11 | - | UNILATERAL-A | doc | insp. | - |
| F22 | `walk.rs` module doc on floorless splines is stale | Style 12 | - | UNILATERAL-A | doc | insp. | - |
| F23 | The speed argument is in the tree twice (`one_way`, `SpeedNear`) | - | Style | UNILATERAL-B | structure | - | insp. |
| F24 | `placed` repeats the opening of `window` and `crosses` | - | Style | UNILATERAL-B | structure | - | insp. |
| F25 | The doubling of a spread is done in three places | - | Style | UNILATERAL-B | structure | - | insp. |
| F26 | `closed` picks the arm to hold by `WindowSpans::Held`, a stand-in | - | Style | UNILATERAL-B | structure | - | insp. |
| F27 | `placed`'s filter closure has two callers, one `\|_\| true` | - | Style | UNILATERAL-B | structure | - | insp. |
| F28 | `pose.rs`'s module docs grow by a section mostly about the walk | - | Style | UNILATERAL-B | doc | - | insp. |
| F29 | Slanted closed-form `Undecided` meetings are left unheld with no row | - | Style (and claim 6) | UNILATERAL-B | claim / code | - | insp. (360 poses gave no instance) |

A's Style 13 raises no defect ("which is enough") and is not counted.

**Judgements.**
- F6: A's case is `SpeedFloor` undecided with `SpeedNear` negative; B's is the mirror image. Same function, same mechanism, same effect, so one defect. Split, it would be one more UNILATERAL-A MINOR and one UNILATERAL-B NOTE, and one bilateral fewer.
- F13 and F14 are weak matches. Split, each becomes one Style each way.
- None of these touches the tally.

## 2. Tally criteria

| # | (a) unilateral MAJOR | (b) class | (c) dedup | (d) executed | (e) fair pair | Enters |
|---|---|---|---|---|---|---|
| F1 | yes, A | code | one finding; the unlisted outcome and the stale row sentence fold in | yes: measured wrong refusals, answered with the hold removed | yes* | **YES** |
| F2 | yes, B | code / contract-API | one finding; Style Q5 and "no pin reads through a consumer" fold in | yes: measured points through the census reader | yes* | **YES** |

\* Both reports are complete and show no interruption. Whether the pair also meets item 4 is not visible to the coder; the orchestrator confirms it.

- **F1, coder read:** `curvature_near` returns the floor-based bound as soon as `SpeedFloor` is proved and never reads `SpeedNear` there. B claims only that the bound is never too low, and says it did not search for needless refusals at the plane hold. B never mentions this defect.
- **F2, coder read:** `placed` returns `found: met.points` unfiltered, and `interiors_meeting` returns any non-empty `found` with no error pushed. B says it is no regression: the row is closed on a reader that did not change. A never mentions `found` or the census reader.

**Near misses**

| # | Fails |
|---|---|
| F4 | (a): bilateral, MINOR. Passes (b) and (d) |
| F5 | (a): bilateral, MINOR. Passes (b); (d) by B only |
| F7 | (a): bilateral, not MAJOR; (b): doc / claim. Passes (d) by B |
| F8 | (a): unilateral but MINOR; (d): read only |
| F15, F16 | (a): NOTE |
| F3 | (a), (b), (d) |
| F6 | (a), (d) |

F9 to F14 and F17 to F29 all fail (a).

## 3. Counts

| | Count |
|---|---|
| Distinct findings | 29 |
| Bilateral | 11 (F3 to F7, F9 to F14) |
| Bilateral MAJOR | 0 |

| Unilateral | MAJOR | MINOR | NOTE | Style | Total |
|---|---|---|---|---|---|
| A | 1 | 0 | 2 | 6 | 9 |
| B | 1 | 1 | 0 | 7 | 9 |

**Tally: A 1 (F1), B 1 (F2).** Each reviewer missed the other's MAJOR outright.

## 4. Contradictions of fact

1. **Which pins guard against over-refusal.** B: the first pin is "the only guard against over-refusal". A's mutant J (hold `4r` for `2r`) turns the first pin and the plane pin red. A's run contradicts B's "only".
2. **How far apart two answered readings can be.** A: claim 2 "held", worst 0.914 zeros over both operand orders. B: "broken as worded for points", 1.13 zeros produced. A's NOTE 1 allows up to about 1.4, so the statuses conflict and the measurements do not.
3. **Whether the gap term is needed.** A: no case found that needs either term *while the full divisor is positive*. B: without the gap term, pairs violate the bound by up to 457 times. Different conditions, so not a strict contradiction. Coder's arithmetic on B's pose: full divisor about −0.029 (`None`), about +0.006 with the term dropped (`Some(0)`). So the term matters by making the divisor non-positive, which A's condition excludes.
4. **What is missing from "Outcomes that moved".** A: the list "misses one" (F1). B names a different one (F8). Each list is incomplete by the other's account. Coder read: `meet_refused` does return an escalation as an error, as F8 says.
5. **What is undisclosed.** B lists the skipped hosted jobs and the crease row's reach; A raises both but does not list them as undisclosed. An omission, not a denial.

Agreed by both, independently: the bound's derivation and constants; `curvature_near` never too low; `C′` across non-crease knots; no finished body holds a crease; the plane pin fires.
