# Coding of A.md against B.md

DEM = DEMONSTRATED, INSP = BY-INSPECTION, "-" = not raised. "unrated" = raised in the claims section with no severity.
"Style" as a severity = raised only in the report's style section.
In an arguable row, the narrower reading of a match is taken: two items match only if they name the same defect, and not merely a shared cause or area.

| # | Defect | A no., severity | B no., severity | Code | Class | Demonstrated | Tally |
|---|---|---|---|---|---|---|---|
| 1 | Faces abutting along edges that lie wholly inside one touch's arc read as sharing material (regression: main says apart) | 1, MAJOR | - | UNILATERAL A | code | A DEM | **yes** |
| 2 | A horn with its vertex off the extremum (its bounds cross twice in the band): a ray or thin wedge leaving the opposite way reads as inside it, so apart reads as shared (not a regression). Includes the false "a horn is ordered the same way" claim. The poses differ (curved against straight third edge); cause, place and wrong answer are the same | 2, MINOR | 1, MAJOR | BILATERAL | code | A DEM, B DEM | no |
| 3 | An overlap with a face that is all but a horn reads as apart, the middle being skipped because one pair is `Ordered` (one pose a regression). ARGUABLE: shares with row 2 the opposite-way ray read against a horn's bounds, but the wrong answer is the reverse, the site is `corners_meet`'s skip and B rates it apart. A never raises it, and says it found wrong answers only toward "shared" | - | 2, MAJOR | UNILATERAL B | code | B DEM (at `cones_meet`) | **yes** |
| 4 | A corner is left unread because of a near miss far away on the whole carriers. ARGUABLE: B says claim 8 partly fell, but on its own 3 and 6, and that ellipses nearly touching elsewhere were not tried | 3, MINOR | - | UNILATERAL A | code | A DEM | no |
| 5 | Refusals the PR body does not list: a circle/ellipse kiss in general position, and a face whose own two bounds leave at a shallow angle. ARGUABLE with row 6 (both say the body's list is incomplete), but the refusals named differ | 4, MINOR | - | UNILATERAL A | doc-or-claim | A DEM | no |
| 6 | Large carriers tilted within the band mostly refuse, and the body does not name it. ARGUABLE with row 5 | - | 6, NOTE | UNILATERAL B | doc-or-claim | B DEM | no |
| 7 | Skipping the middle past a `Refused` pair costs avoidable refusals. ARGUABLE: A says only that this part is held by no row (row 10), not that it costs answers | - | 3, MINOR | UNILATERAL B | code | B DEM | no |
| 8 | No row holds the "one horn twice" early return | 5, MINOR | 4, MINOR | BILATERAL | test-gap | A DEM, B DEM | no |
| 9 | No row holds `Corner::holds`' `Along` arms | 5, MINOR | 4, MINOR | BILATERAL | test-gap | A DEM, B DEM | no |
| 10 | No row holds `Refused` in `apart` | 5, MINOR | 4, MINOR | BILATERAL | test-gap | A DEM, B DEM | no |
| 11 | No row holds the `alike` check (the author's known survivor) | 5, MINOR | claim 13, unrated | BILATERAL | test-gap | A DEM, B DEM | no |
| 12 | No row holds `About::Along` being kept from the tangents. ARGUABLE: B lists "line contact" as red when switched off, perhaps another mutant; B raises no gap | 5, MINOR | - | UNILATERAL A | test-gap | A DEM | no |
| 13 | No row holds `middle`'s all-but-a-horn arm | - | 4, MINOR | UNILATERAL B | test-gap | B DEM | no |
| 14 | `corners_meet`'s middle rule is held by one row only | 5, MINOR | - | UNILATERAL A | test-gap | A DEM | no |
| 15 | Two rows over the gate's time bar and off the slow list (class is the nearest fit) | 6, NOTE | - | UNILATERAL A | test-gap | A DEM (timed) | no |
| 16 | `Runs::Line` has an arbitrary (-1, 1) span, whose ends can unread a pair against a spline (also in A's style section) | 7, NOTE | - | UNILATERAL A | code | A INSP | no |
| 17 | `reads` returns `says`'s error before asking the carriers | 8, NOTE | - | UNILATERAL A | code | A INSP | no |
| 18 | geom-brep README loses its *Not yet* marker while a row for readers that still break the rule is filed | - | 5, MINOR | UNILATERAL B | doc-or-claim | B INSP | no |
| 19 | topo README says nothing of the new rule. ARGUABLE with row 18 (README upkeep), but another file and another omission | claim 14, unrated | - | UNILATERAL A | doc-or-claim | A INSP | no |
| 20 | No hosted test ran on this head; the gate is green over skipped jobs. A says only that it did not look | - | 7, NOTE | UNILATERAL B | doc-or-claim | B INSP (job status) | no |
| 21 | `Corner::holds` is a second dispatch in front of `wedge_holds_tied`'s own | Style | Style | BILATERAL | style | A INSP, B INSP | no |
| 22 | `About` and `RayPair` are two enums for one thing, mapped by hand. ARGUABLE with row 23: both note `TwoRays` is not used by the census | Style | - | UNILATERAL A | style | A INSP | no |
| 23 | `RayPair::Unread` means four things. ARGUABLE with row 22 | - | Style | UNILATERAL B | style | B INSP | no |
| 24 | `corners_meet`'s doc argues at length for what is one `same` flag. ARGUABLE: B calls the same argument false, as part of row 3 | Style | - | UNILATERAL A | style | A INSP | no |
| 25 | `touch_arc::holding`'s "well within it or well out" is an unenforced invariant | Style | - | UNILATERAL A | style | A INSP | no |
| 26 | `holding` takes a slice whose count changes its meaning | - | Style | UNILATERAL B | style | B INSP | no |
| 27 | `overlap_touch_rows` asserts an absence and lost the count that proved the pose was reached | Style | - | UNILATERAL A | style | A INSP | no |
| 28 | `a_touch_answers_only_within_its_arc`: the tip case asserts only `Undecided` | Style | - | UNILATERAL A | style | A INSP | no |
| 29 | `whole.rs`'s header promises placing that is done in topo | Style | - | UNILATERAL A | style | A INSP | no |
| 30 | `Angles::Decided/Asked` is a boolean knob threaded through `cones_meet` | Style | - | UNILATERAL A | style | A INSP | no |
| 31 | `census.rs` is over 30,000 lines; the corner reading could live beside `touch_arc.rs` | Style | - | UNILATERAL A | style | A INSP | no |
| 32 | `overlap.rs` and `census.rs` each have a `corners_meet` with different ladders | - | Style | UNILATERAL B | style | B INSP | no |
| 33 | `RayPair`'s docs in `validate.rs` still describe tier 3 only | - | Style | UNILATERAL B | style | B INSP | no |
| 34 | The six-probe table with hand-placed `flipped` calls is hard to check | - | Style | UNILATERAL B | style | B INSP | no |
| 35 | The horn row's premise leaves out the failing case (tip only at the extremum) | - | Style (also in 1 and claims 13) | UNILATERAL B | style | B INSP | no |

Not coded as findings: claims both reports leave "not settled", including the already filed lever row (claim 12); undecided counts at `Interval` boxes that neither calls a defect; B's sweep rows that are red on the merge base too.

## Counts

- Rows: 35
- Bilateral: 6 (rows 2, 8, 9, 10, 11, 21)
- Unilateral to A: 17 = MAJOR 1, MINOR 4, NOTE 3, unrated 1, style 8
- Unilateral to B: 12 = MAJOR 1, MINOR 3, NOTE 2, style 6
- Demonstrated unilateral: 10 = A 6 (rows 1, 4, 5, 12, 14, 15), B 4 (rows 3, 6, 7, 13)
- Tally rows: 2 (row 1, A; row 3, B)
