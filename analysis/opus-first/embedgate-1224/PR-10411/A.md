Review report, PR 10411

# Review report, PR 10411

**Verdict: APPROVE-WITH-FIXES.** No crossing pair was certified in about 9,000 oracle asks, and the cover holds by inspection. The fixes are a refusal that now costs the whole budget, one false step in the proof text, doc and tracker gaps, and rows that cannot go red.

Frozen head `f49d455de9`. Scratch is in `/scratch/` (`r10411-scratch.rs`, `r10411-mutants.patch`); the clone is restored. The test harness was built at opt 0 with libraries at opt 1; mutants were switched by an environment variable.

## What was run

- **Plane oracle** (my own: half-plane and circle membership sampled on the planes' common line, none of the PR's `common`/`holds`). 2 and 3 visits, lines and arcs to 10/m, sectors from 1e-6 rad to π − 1e-6, partners in a sector, hugging a wall to 1e-7 rad, under a bending wall, between visits.
  - Valid faces, 3 × 1,200 asks (one loop, a loop each, arms cross-paired): 151 certified, 2,196 crossing, none both.
  - Overlapping sectors, 3 × 1,200: 129 certified, none crossing.
  - Cells with the vertex on a side or corner, 935: 77 certified, none crossing.
- **Moved corners** (each visit slid ≤ 1.3ε, partner slid and lifted), 1,200: the deepest common point of a certified pair is 1.66ε with the visits together and 1.81ε with each visit alone. Two passes concede no more than one.
- **Cylinder**: fins at 88 headings × 3 cells × 4 fixtures (two with a parallel's row stored a turn away): none certified along a visit, 38 of 46 clear ones parted.
- **Liveness**: 250 of 250 ordinary unmoved bodies parted. With corners slid ≤ 0.9ε, 1,185 of 1,200 parted together against 1,194 each visit alone.
- **The PR's rows**: 11 pass. `injective::` and `clearance::` fast set: 1,130 pass.
- **Sweep row**: passes at 1e-9, 1e-6 and 1e-12. With the reading switched off it is refused `Departure` on `6v1`/`10v3` at 1e-9 and 1e-6.
- **Removal table reproduced**: a visit dropped 10 red, unread skipped 3, widening none, first corner 1, walls not held 1, reflex 1, reach 1, wrong pairing 10, stray wall 1, whole reading 10.

My oracle went red under "visit dropped", "unread skipped" and "reflex let in", but not under "walls not held" at N=200.

## Findings

**MINOR 1. A refusal that was immediate now costs the budget.** `injective.rs:18438` (`visits_unread`). Sure, demonstrated.
A visit of a line running on into a tangent arc (180°), beside a visit of two arcs, is `Local` at every depth from 1e-2 to 1e-8 m. With the reading off, the same cells are `Structural`. The quadrant answers `Local` for an undecided side (`present_vertex_corner`), and `visits_unread` passes a visit's `Local` through. Its doc says a run through the vertex is the `Structural` case; for a line and a curve it is not.

**MINOR 2. A step of the cover argument is false, though its conclusion holds.** `injective.rs:18497`. Likely, by inspection.
"Beside `V` the face is its visits' sectors, so it is zero there" fails when the loops pair arms across sectors. Sectors [0,50], [120,170], [240,290] with each arrival paired to the previous sector's leaving arm give three convex 170° visits, and the count less "in the face" is 1. The cover survives because the difference is constant and an off-face point makes it ≥ 0, so the zero is not needed. `present_plane`'s older `sectors` comment already says "however the walks pair the edges".

**MINOR 3. No row pins several things.** Sure, demonstrated by mutants.
- `visits_unread`'s `Structural → unread` arm: returning the visit's own answer leaves all 11 rows green. `visit_rows.rs:252-253` assert only `is_err()`.
- The corners' shift to one copy (`read_visits`): removed, 11 green. With a parallel stored a turn away, every clear fin is then refused (38 → 0).
- `Among::near`'s first-corner branch (`:18397`): replaced by the cell's middle, nothing changes in any row or oracle.
- The widening (claim 9): removed, nothing changes in the rows, the sweep row, or 1,200 moved bodies. A unit row can show it: `present_vertex_corner` with a far corner in `Among` gives `y` to 0.069 against 0.023. So "below what a row can tell" is true only of rows through `present`. The proof needs it only so that "beside V" lies in `C`.

**MINOR 4. The grant check is not of the reading under test.** `visit_rows.rs:149`, `cut_corner_rows.rs:237`. Sure, by inspection plus one run.
`held_to_the_grant` rebuilds each visit as a face alone and reads that face's pieces, not the `Sectors` pieces `read_visits` made. Under "every visit at the first corner", `each_visits_corner_is_held…` fails at a liveness line (`0.9ε each`), not at a grant.

**MINOR 5. README bullet lacks *Not yet*.** `crates/topo/README.md:767`. Sure.
It states the rule whole. Unread still: a reflex visit with a curved wall, two coordinate lines on a cylinder, the narrow corner at 1e-12. Two have tracker rows; the reflex visit has none and is disclosed in the body only.

**MINOR 6. The closed issue lists three bodies and the body row asks one.** `curved_notch_pinch.rs:508`. Likely.
The plane face `1v3` (pose 0,3,2) and the other ops' `20v5` are not asked the embedding question.

**NOTE 7.** `work/embedcorner/a-chart-face-pinched-…md:36`, "It is `Structural` there", will be stale at merge or is ambiguous. Likely.

**NOTE 8.** Both new tracker rows cite `probes/small-balls-and-pinched-walls/…`; no such path is tracked on the head or on main. Sure.

**NOTE 9.** `read_visits`' doc (`:18473`) says a reflex visit "is `Structural`". The cell answers `unread`: a line and reflex arc beside another line is `Local` at every depth, the same as with the reading off. Sure, run.

**NOTE 10.** PR body "Run on this head (`30b0db8de09`)": the head is one tracker commit later.

**NOTE 11.** With slides ≤ 0.9ε, 9 of 1,194 bodies parted visit by visit are refused together. The same 9 are refused with the widening removed, so it is not the cause. Run; unsure whether it matters.

**Corrections to the dispatch.**
- Claim 3: `leaves_line`, the copies scan and `reach_holds_only` all read the widened region; the piece is `R ∩ Q` of it.
- Claim 2: a slit's end, a slit through `V`, a closed edge, a seam and a wall on two visits all fail `visits_at`'s count. By inspection.
- Claim 8: `beside_line` and `present_cut_corner` both need exactly two walls, so neither newly reaches these cells.

## Style

- **Q1, likely.** A visit's corner has two spellings. `Among.corners` takes the arriving wall's start (`:18527`); the readers take the straight wall's or the lower-keyed curve's. Each `R` is widened to the first, not to what the other visits are read at. `visit_rows::told`/`alone`/`walls_and_vertex_1` nearly repeat `parted_near`/`both_rims_and_vertex_1`.
- **Q2, sure.** `read_visits` carries about 55 lines of argument for 45 of code, and the one false step is in it.
- **Q4, likely. Marks most.** `unread_corners` (`:12188`) and `beside_curve` (`:12314`) still say such a corner "is read by no presentation, at any depth". `read_visits` now reads it. The code is right and the text is stale. `stuck`'s "A plane's pieces" comment (`:24805`) now covers cylinder sectors too.
- **Q6, sure.** "A face with a reflex visit" is disclosed and not scheduled. The removal table was not rerun after main merged; it reproduces here.
- **Q7, unsure.** `among: Option<&Among>` is threaded through four functions with `None` at five call sites and two `too_many_arguments` allows; `quadrant` shadows `walls`.
- Q3 is MINOR 3 and 4. Q5 and Q8: nothing further.

## Ratings

- **Idiom and structure: 4.** `each_visit` and `visits_at` are lifted out and shared with the line-only path; the `among` threading is the cost.
- **Test quality: 3.** Every soundness guard has a red row, but four behaviours have none and the grant assertion reads another presentation.
- **Honesty of docs and comments: 4.** The body's table and its admission both reproduce; the faults are one false proof step, two stale docs and the missing *Not yet*.

## Not checked

- Topo's full fast set: stopped at 863 of 5,305. Three `boolean::` rows were red (`every_withdrawn_tolerance_stays_withdrawn` and two `section_cert_spline_pair_rows`), the same with the reading switched off, and not compared with a base build.
- Slow sets, clippy, gates. `work.py lint` is clean.
- Cylinder: three visits, a vertex beside the seam, a curved partner. The turn handling is by inspection and the turn-away fixtures.
- A grant check against the actual `Sectors` pieces, the plane body and other ops of the issue, and the `tied_apart` arm with a multi-visit face (inspection only).
- The 1e-12 refusal's cause.
