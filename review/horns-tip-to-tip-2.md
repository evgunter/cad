# Second review: horns-tip-to-tip (PR 9617), DUAL unit, letter M

Frozen head reviewed: `b2f3ade89c` (merge-base with main `770ef2e487`, which is
main with PR 9614). Read in full: the style lane, `CLAUDE.md`, the program, the
unit row, the PR body (no comments on the PR), the implementer brief, the first
review (`f8220933ef`) and the fix brief, the diff (`git diff origin/main...b2f3ade89c`),
and the code it reads: `present_plane_corner` and `rise_from_vertex` whole,
`present_vertex_corner` whole, `walk_from_vertex`, `LensVertex::tied`, `lens_leaves`,
`lens_parts`, `tie_between`, `curved_walls`, `after_quadrant`, `wedges_apart`, the
`Zero::Point` consumers, and every row the diff adds or edits.

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 1 MINOR, 6 NOTE. Nothing found blocks
soundness. The MINOR and NOTEs are about prose and pins.

I could not build a face point outside the wedge on a family of 6,480 readings,
and a 10% understatement of `k` is caught by that family and by one of the PR's
own rows. The whole slow set of topo, sweep and editor-core at the head red exactly
the rows it reds at the merge-base, with the same messages (each package: the same failing set at both commits, with the same panic messages). Each
adjudicated fix checks out against its runs. What is owed: one doc sentence that is
false about its own row, and some smaller doc and pin points.

## Probes I ran (MEASUREMENT ONLY, hosted `probe.yml`, `--profile ci`)

| branch (`embedcorner/review-horns-tip-to-tip-2-…`) | commit | what | run | result |
|---|---|---|---|---|
| `-probe-slow-topo`, `-slow-sweep`, `-slow-ec` | `b2f3ade89c` (the head) | the slow set alone (`-E 'not default()'`, `--ignore-default-filter`), ε default | 50579096756, 50579100508, 50579104009 | topo 432 run, 12 red; sweep 1469 run, 18 red; editor-core 777 run, 18 red |
| `-probe-base-topo`, `-base-sweep`, `-base-ec` | `770ef2e487` (the merge-base: main with 9614) | the same | 50579098634, 50579102193, 50579105944 | topo 12 red; sweep 1469 run, 18 red; editor-core 18 red. The same rows red at the head, with the same messages (topo's `square_search` fuzz differs only by its random seed) |
| `-probe-eps6`, `-eps9`, `-eps12` | `b2f3ade89c` | the fillet joint row, the bar row at both scalars, and `verbs_germarms::a_bar_tangent_to_the_wall_…` at ε 1e-6, 1e-9, 1e-12 | 50579144341, 50579150233, 50579156052 | all 4 pass at each ε |
| `-probe-rows` | `f6b57f4f59` (head + my rows) | `review2_probe_holds`, `review2_probe_tally` in `lens_reading_rows` | 50580869675 | holds passes; tally red by design (it prints) |
| `-probe-k09` | `d5902eafb8` (the same + `k = k.max(slope * 0.9)`) | my rows, `lens_reading_rows`, `presentation_rows` | 50580875616 | red: `a_corner_at_a_vertex_alone_is_cut_there_only_where_its_curve_leaves_forward` and my holds row (worst offence 3.4e-3) |

An earlier run of the probe rows (50579602960, `cb5c71bf4e`) was red because my
face predicate counted the region behind `V` between the line's continuation and the
circle as face. That region is outside the face. Fixed in `f6b57f4f59`; not a finding.

**The probe family** (`review2_corner`, `review2_family` on `-probe-rows`): `E` at
headings 0°, 37° and 200°, of length 1, 0.3 and 2.5, `V` at the origin and at
`(0.3, −0.2)`, the loop leaving `V` along `E` and arriving; `O` a circle of radius 0.5
or 0.1 leaving at 0° (a tied horn), 3°, 20°, 45° and 80° bending away from `E`, and
20°, 45° and 80° bending toward it; six cells (about `V`, `V` a corner of the cell,
the cell wholly behind `V`, a cell so thin `O` leaves it through the top, a cell past
`V`). Each is read by `present_plane_corner` at a vertex shared alone and by the
whole `present_plane` dispatch. 6,480 readings: 6,252 wedges, 72 refused `Local`
(the 80° curve that turns back over `V` inside a 0.1 circle, and a 20° cap that
returns into the cell); the worst face point outside what is presented is 6.9e−18
(parameter units). The tied horns turned ±1e−15, ±1e−12 and ±1e−9 off their line, at
all three headings and both loop orders, through the dispatch: all wedges, every face
point inside.

## Claims

### 1. Every face point of a horn's cell at a vertex alone lies in the wedge: HOLDS (confidence: high)

By inspection and DEMONSTRATED on the family above.

- The map is `V + s·run + t·(run + k·bv)`, `run = ±a`. `toward_face` turns `a` a
  quarter, so `|bv| = |a|` and `lin` reads both axes in units of `|a|`: a face point
  at run `x′` and height `y′ ≤ k·x′`, `x′ ≤ reach`, is `t = y′/k ≤ x′`,
  `s = x′ − t ∈ [0, reach]`. The family's rotated and scaled lines check this.
- `O ∩ R` is one run from `V`: `walk_from_vertex` reads every piece whose box meets
  `R`, and a piece meeting `R` after one that missed is `Unread`. So for any point of
  `O` in `R` every piece from `V` to it was read and bounded.
- With `beside` empty and no second corner, the only boundary in `R` is `E` and `O`.
  If `O`'s far end `F` is in `R`, the edge leaving `F` is in reach and so beside,
  unless the face has two edges (then `F` is `V′` on the line and the face is the
  D-shape under `O`, still under it).
- `O` leaves through the top: the points past it stand at most `y.1 ≤ k·x₀ ≤ k·x′`.
  Through the right side: all of `R` is under `O`. It cannot leave through the bottom
  (`leaves_line`/`lens_leaves`) or the left (its run is positive).
- Turning back: a piece with a run not decided positive is halved to `LEAVES` and
  then `Unread`; `read` never answers `Negative`, so never `Reflex`. The family's 80°
  curve shows it.
- The cell wholly behind `V` (zero at `R`'s far corner, the wedge on `E`'s side):
  the face's part of the cell is within the band of `V`, which the wedge holds (cell
  3 in the family).

### 2. `rise_from_vertex`'s `k` bounds `O`'s height over run everywhere in `R`: HOLDS (confidence: high)

- The run's sign is `enclosure_sign_as` (`Margin::sign_of` against
  `Band::enclosure_sign`): `Positive` only where the enclosure excludes zero.
- `ChartCurve::rate` encloses the derivative over the whole piece (`rate_box`), in
  the frame's linear part. The ratio is `Interval / Interval` (outward rounded), its
  divisor's lower end strictly positive, and only its upper end is kept. No `f64`
  division. The quotient of the two boxes holds every `y′(ξ)/x′(ξ)`, so Cauchy's
  mean value theorem puts each piece's chord slope under it.
- Near `V`, on a horn, the run's rate is the curve's speed, so it does not go to
  zero. Where it does (a curve leaving square to the line) the sign is undecided and
  no wedge is read.
- A piece the walk halves updates `k` only for halves it signs, and an unsigned half
  that meets `R` ends the walk as `Unread`.
- Sensitivity (Q3): under `k·0.9` the family reds (558 of the 6,252 wedge readings
  leave a face point out, worst by 3.4e−3, all at the 20°, 45° and 80° curves), and
  so does the PR's 20° row. The horn cases do not: a convex
  horn's face lies under its chord, half the bound.

### 3. A tied corner whose side `B` reads Negative is never truly reflex beyond the band: HOLDS on the narrowed arm (confidence: high)

- The arm no longer uses `tie_between`. It reads `LensVertex::tied(b, v, vc, (e.key,
  o.key), [End::of(e, v), Some(end)])`: tier 3's tie at this `V`, between these two
  edges, at the line's end at `V` and the curve's end the corner reads. A closed
  curve's other end does not match.
- Given that tie, the corner is a horn or the full turn. With the loop's orientation
  fixed, a curve that stands past `E` onto `E`'s face side and arrives at (or leaves)
  `V` along `E`'s ray bounds a horn; the full turn has the curve on `E`'s other side.
  So "the tie's parting decided onto the face side" holds of the horn alone.
- I could not build a truly reflex tied corner the arm answers `Local`. A curve that
  dips under the line and then crosses it above, so that tier 3's parting at its arm
  is onto the face while the corner is reflex at `V`, crosses `E` within the band:
  the module's standing concession.
- The narrowed arm also applies on a cylinder's chart (`quadrant_chart`). There no
  line reading follows (`a-horn-on-a-curved-faces-chart-is-read-by-no-corner`), so
  `Local` only splits the cell to the floor. See NOTE 4.

### 4. No body's verdict moves from Crosses to Embedded: HOLDS (confidence: high)

DEMONSTRATED. Coverage at the head before this review: `gate ok` green
(`test (kernel)`, `closure tests`, and the 9-row slow set of the tests the diff
touches, the fillet joint row and the bar row at both scalars among them); the
editor-core and sweep default sets at `ca743cb4dd` (6,428 passed, run
50573204998), whose production code is the head's (`git diff ca743cb4dd b2f3ade89c`
touches only `#[cfg(test)]` rows, a test file's doc and `work/`). Not run by the PR:
the rest of the slow set, and ε other than default.

This review ran the whole slow set of topo, sweep and editor-core at the head and at
the merge-base (table above). Each package reds the same rows at the head as at the merge-base (topo 12, sweep 18, editor-core 18 of 432, 1,469 and 777 run), and the panic messages match line for line once thread ids and fuzz seeds are set aside. So no slow row reds at the head that does not red on main, and none of those reds is this PR's. The three sweep rows at ε 1e-6, 1e-9 and
1e-12 pass. Through the gate (claim 5) the editor-core tangency rows move only from
`Departure` refusals to passing; none reads `Crosses` with the fix or without it
(runs 50573201818, 50575395921, checked).

### 5. The gate witness fails without the fix and passes with it; is the measure fair? HOLDS (confidence: high)

- The gate has not moved: `origin/embedgate/gate` is still `10dca666b7`.
- `…-fix-gate-measure` `21d5bcd189` merges `ca743cb4dd` into the earlier measure
  `be2ee0c06a`. `present_plane_corner`, `rise_from_vertex`, `present_vertex_corner`,
  `walk_from_vertex`, `leaves_line`, `lens_leaves`, `lens_parts`, `corner_reach`,
  `wedges_apart` and `impl LensVertex` are byte-identical to the head's.
- The baseline `ba53e422f0` differs from it in two lines of `injective.rs` alone:
  `wedge.filter(|_| false)` and the Negative arm back to `Structural` always. The
  conflict resolutions sit under both, so they cancel.
- The baseline keeps 9614's cut on, so it measures this PR on top of 9614, which is
  the right comparison now that 9614 is on main.
- Runs: 50573167578 passes all three rows; 50573169024 fails all three with the row's
  `Uncertified { a: 10v3, b: 16v1, shared: Vertex(14v1), arm: Departure }`.

### 6. The sweep row certifies the pair at both scalars in all five poses, and M2 reds it: HOLDS (confidence: high)

The row asserts `Embedded` for the whole body and each of the 91 pairs, in each pose,
and `across == 40`. Green at the head (`gate ok`'s slow-set job) and at ε 1e-6, 1e-9
and 1e-12 (my runs). M2 (`b35621cc6d`, run 50573078264) reds it at f64 and at Interval.

### 7. M4 and `second.is_none()`: keeping the guard is correct; M4 surviving was honest scope (confidence: likely)

By inspection, agreeing with the first review's probe. With a second corner the face
in `R` is still under `O`: `O′` leaves `V′` onto the face side, under `O` (it cannot
cross it), and only takes face away. So the guard is not a premise of soundness, and
dropping it would also be sound. Keeping it is conservative scope, and its cost is
liveness on a line so short that one cell holds both its corners, which no measured
body needs. The new pin (`far_horn_piece` asserted not a wedge) pins the scope itself,
which is the only thing a row can red when the dropped guard presents only true
supersets. That is honest, and the row's doc says so ("the wedge's scope, which no
face point needs"). Extending the wedge to second corners is a liveness choice for
when a body needs it.

### 8. Interaction with PR 9614: HOLDS (confidence: high)

The wedge reads its own `beside.is_empty() && second.is_none()` on the zero, after
the cut. Where 9614's relaxed guards cut with a wall beside or a second corner, the
zero is `Zero::Point` and the wedge is not read: the rectangle is presented, as 9614's
rows expect. Where the wedge is read, the cut was made under the same conditions as
before 9614 (no walls, no second corner), so every premise the wedge's argument uses
is in its own guard and in the walk over the cut `R`. The PR's table reports 9614's
cut rows still red under M5 on the merged code (run 50573083200, checked).

### 9. MAJOR 1 is closed honestly: HOLDS (confidence: high), with one imprecision (NOTE 2)

- Runs checked, printed cell by cell: `6c95c58840` (Negative arm back to
  `Structural`, 9614's cut on, run 50573073800): all ten cells `Embedded`.
  `a50daded6b` (the cut's guards back to the absence test, this PR's arm on, run
  50575420070): all ten `Embedded`. `5e8476c0ef` (both off, run 50573098012):
  `Interval` as built and a hundred out refuse `Uncertified { a: 9v3, b: 11v5, shared:
  Vertex(18v1), arm: Departure }`, the rest `Embedded`. Each path alone certifies
  both cells.
- The tie path's certificate is not a rounding read as a parting. `Local` presents
  nothing. What certifies in the smaller cell is a reader with its own guards: the
  line's reading from the tie (`lens_leaves`: the parting's side decided by sign, the
  bend decided past the band at the tie's arm) and, at a vertex alone, the wedge.
  Neither reads `B`.
- The row passes at ε 1e-6, 1e-9 and 1e-12 at the head (its 1e-12 pins hold).
- The row's doc says what the code does, with one imprecision (NOTE 2).

### 10. The narrowed Negative arm is sound and not a fresh instance of the defect: HOLDS (confidence: high)

- `self_intersection_departure_side` is `enclosure_sign_as` of
  `(parting_dir · past) · across`, all enclosures: decided, not rounded. `across` is
  `jet.du·n₀ + jet.dv·n₁`, the same `n` that signs `B`.
- "The tie's parting decided onto the face side" is the right condition for `Local`
  (claim 3). The first head's arm answered `Local` for the full turn too; the new row
  `a_tied_full_turn_at_a_vertex_alone_is_refused_structural` pins the difference, and
  M8 (run 50573076660) reds it.
- Against main, nothing new is `Structural`: main answered `Structural` on every
  Negative reading. Against the first head, a tied horn whose parting the sign does
  not decide is now `Structural`. On a plane the parting is in the plane and square
  to the ray, so its sign against `across` is decided. I found no such corner.
- Not a fresh instance: the arm reads the tie by its ends (NOTE 1 of the first
  review closed here). The same "is this tie a horn" fact is now read in a second
  place by a second spelling, and tier 3 already records it; see Style 1.

### 11. MINOR 2–4 and the corrections: HOLD (confidence: high)

- Evidence is on `ca743cb4dd` (mutants, gate measure, editor-core and sweep) and
  `b3bf30c1f4` (M7b), whose production code is the head's.
- P3 row (`a-tied-corners-quadrant-is-presented-…`): honest; filed P3 as liveness
  with what to do. P2 row (`the-editor-core-tangency-unions-…`): its counts match
  the runs (22 of 24 with the fix, 15 of 24 without; every red a `Departure` refusal,
  no `Crosses`). `work.py lint` passes.
- `the_wedge_under_a_curve_is_read_with_no_wall_beside_and_no_second_corner` reds
  under M4 (run 50573081484, its only red).
- The wedge's doc states the absence test in words ("no wall is beside and
  `corner_reach` read no second corner"), and says the second corner is scope.
- The corrections are made: the PR body says run 50541939093 concluded failure (one
  row red on main), and the sweep row's module doc now says the ray rises at the
  greatest slope, not the chord's.

### 12. The `k/2` row reds under M7 and asserts what its name says: HOLDS, with a false doc sentence (MINOR 1) (confidence: high)

M7b (`d7bbf427de`, run 50574403128) reds the row and nothing else. The added case
asserts the 20° curve is a wedge and that every sampled face point is inside it,
which fits the row's name. It also reds under `k·0.9` (my run 50580875616), so it is
tight to about 10%.

## Findings

### MAJOR

None.

### MINOR

**MINOR 1. The 20° row's doc says the slope the curve leaves at is twice its chord's
over the cell. It is not.** BY-INSPECTION (sure). `crates/topo/src/injective.rs:66927-66929`
("its face reaching up to the slope it leaves at, twice its chord's over the cell").
The curve is a unit circle leaving at 20° and bending toward `E`. The row's cell is
`((−0.01, 0.05), (−0.01, 0.01))`, so `O` leaves it through the top at `x ≈ 0.028`,
having turned under 2°: the leaving slope is `tan 20° ≈ 0.364`, and the chord's over
the part of `O` in `R` is about 0.347, a ratio of about 1.05. "Twice the chord's" is the horn's ratio, not this curve's.
That ratio is the reason this case reds M7 where the horn does not, so the sentence
misstates the row's own mechanism. Owed: the sentence corrected.

### NOTE

**NOTE 1. `is_wedge` cannot tell the wedge from `present_vertex_corner`'s quadrant
through the dispatch.** BY-INSPECTION. `injective.rs:66878-66884`, used at
`:66439-66453` (`a_horn_off_a_shared_line_is_read_from_its_tie_its_zero_named_by_the_share`,
read through `present_plane`). `present_quadrant` (`:15642-15650`) also presents
`x: (0, …)`, `y: (0, …)`, `Zero::Point(XLo, YLo, v)`, with a second axis `B` that
leans off the curve, not square to `A`. So the row's assertion `(0, 0), is_wedge,
Point(XLo, YLo, V)` would still pass if the dispatch stopped at the quadrant. On
`present_plane_corner`'s own output (`the_wedge_…_no_second_corner`,
`plane_corner_on`) the test is sound. The doc's "as the line's affine frame's are"
says which frame it compares with; the row does not keep to it.

**NOTE 2. "This PR's tie reading alone" kept the wedge on.** BY-INSPECTION.
The PR body's MAJOR 1 table and the fillet joint row's doc
(`crates/sweep/tests/rest_nested_strut.rs:383-388`) say each reading alone certifies
the cells. Run 50575420070 (`a50daded6b`) put back only the cut's guards; the wedge
stays on. So it shows that this PR alone certifies them, not the tie reading alone;
the smaller cell may be parted by the wedge. The row's doc does not name the wedge;
the P1 row's added line says "PR 9617 … parts this witness on its own", which is
accurate.

**NOTE 3. The fillet joint row cannot red if one of the two paths regresses.**
BY-INSPECTION (Q3). With both 9614's cut and this PR's arm certifying the two cells,
the row stays green with either path broken (runs 50573073800 and 50575420070 print
every cell `Embedded` with one path off). Each path is pinned elsewhere: M1 reds
`a_horn_whose_arc_leaves_a_rounding_off_its_line_is_read_from_its_tie`, the full-turn
row and the bar row at f64; M5 reds the cut rows. Recorded, so a later reader does
not take this row as either path's pin.

**NOTE 4. On a cylinder's chart the narrowed arm defers to a reading that does not
exist.** BY-INSPECTION. `present_vertex_corner` serves planes and cylinders
(`quadrant_chart`, `:14790-14792`). Its doc (`:14903-14912`) says a tied horn's
`Local` "leaves the corner to the line's reading from the tie (`after_quadrant`,
`present_plane_corner`)". On a cylinder the curved dispatch asks the corner first and
the quadrant only after (`quadrant_first`, `:9443-9450`), and no corner reads a horn
there (`work/embedcorner/a-horn-on-a-curved-faces-chart-is-read-by-no-corner.md`). So
the cell is split to the floor and refused `Uncertified` there instead of
`Structural` at once. The change is sound; what changes is the refusal's type and
the depth spent. No row asks a tied horn on a cylinder. The PR's addition to that
work row says the quadrant "now answers `Local`", which is the same fact.

**NOTE 5. The brief's claim 3 reads the head as using `tie_between`.** It reads
`LensVertex::tied`, with the parting's side (claim 3). The brief's claim 4 ("the
whole-package probe at `0e558b4427` lost its runner; editor-core and sweep were probed
at `8e968c1182`") describes the first head; at this head they were re-taken at
`ca743cb4dd`. Claim 5's "8 conflicts" is the first measure; the fix pass's merge adds
two more resolutions on top of it (`.config/nextest.toml`, a `profile` test file).

**NOTE 6. The parallelogram can be much larger than `R`.** BY-INSPECTION (carried
from the first review's NOTE 4, argued down in the fix pass). The wedge reaches `2·reach`
along the line at its top and `k·reach` high, whatever `R`'s top. Near a curve leaving
close to square to the line, `k` has no cap. It stays a superset. The cost is the
bound a curved separator takes over the region. The slow set shows no row it moves
(claim 4).

## Corrections to the dispatcher's claims

- Claim 3: the head's Negative arm reads `LensVertex::tied` and the tie's parting,
  not `tie_between` (NOTE 5).
- Claim 4: the coverage named there is the first head's; the head's evidence is at
  `ca743cb4dd`, production-equivalent. The rest of the slow set was not run at the
  head before this review; it is now, and it is clean against the merge-base.
- Claim 5: two resolutions on top of the eight (NOTE 5).
- Claim 9: the run that shows "this PR's tie reading alone" kept the wedge on (NOTE 2).

## Style

Exercised: Q1 (prose sweep over 14,000 to 17,000 and a data sweep of the readers of
`parting_dir` and `SELF_INTERSECTION_DEPARTURE_SIDE`), Q2, Q3, Q4 (sweep of every
citation of `present_vertex_corner` in `crates/`, `docs/`, `work/`), Q5, Q6, Q7.
**Q8 not done as written:** `injective.rs` is 69,864 lines. I read about 2,400 of
them: lines 14,260 to 14,710, 14,860 to 15,010, 16,010 to 16,300, 16,440 to 16,590,
9,370 to 9,520, the module doc's first 200 lines, the `Zero::Point` consumers, and
every touched row.

1. **A third reading of "is this tie a horn".** `injective.rs:14976-14982` against
   `:16213-16214` (`lens_parts`), and `crates/topo/src/rest_facts.rs:82-95`. The
   narrowed arm computes `(parting_dir · past) · across` against the face side,
   which `lens_parts` computes as `end.past.dot(n) * face`: two spellings of one
   test. Tier 3 already decides the same fact and records it: `TiedVertex::horn`
   names the face and whether it is the horn between the two sides (`Cusp`) or
   everything but it (`Slit`) (`tied_vertex.rs:768-786`). The question's `Tie` drops
   it, so injective re-derives it from the parting. Q1. likely.

2. **Two closures named `horn` with different meanings, a few hundred lines apart.**
   `injective.rs:14522-14531` (in `present_plane_corner`: the tie's reading of a curve,
   `Option<Result<(), _>>`) and `:14976-14982` (in `present_vertex_corner`: whether the
   tie parts onto the face, `Option<()>`). Q7. unsure.

3. **`is_wedge`'s premise holds only on one path of the rows that use it.** See
   NOTE 1. `injective.rs:66878-66884`, `:66439-66453`. Q3. likely.

4. **The module doc names only the quadrant at a vertex alone.**
   `injective.rs:71-74` ("At a vertex the pair shares alone, a corner of a line and a
   curve, or of two curves, is the quadrant of an affine chart about it"). On a plane
   such a corner is now usually the wedge (`present_plane_corner`). The ε-concession
   list was updated (`:196-199`); this sentence was not. Q5. likely.

5. **`after_quadrant`'s doc says a `Local` quadrant is "a straight angle".**
   `injective.rs:9456-9463`. A tied horn read across its line is now `Local` by
   design, and a horn is an angle of zero. Probably imprecise before this PR too (an
   undecided horn was already `Local`). Q4. unsure.

6. **`present_vertex_corner`'s doc defers to a reading that exists only on a plane.**
   NOTE 4. `injective.rs:14903-14912`. Q4. likely.

7. **A disclosed non-reconciliation with no schedule.** The PR body (S10): "the
   table's other `self_intersection_departure_side` row stays as it was: `opening`,
   `opens_at_vertex` and `pencil` read that site too and are not named there; not
   reconciled here." That is a known gap in a hand-kept table
   (`work/embed/five-more-injectivity-margins-are-levered-at-a-cell-of-the-sweep.md`)
   with no row and no unit. Q6. sure.

8. **`present_plane_corner`'s header is still four bolded parts, about 77 lines.**
   `injective.rs:14314-14390`. The wedge's part is now 22 lines for about 30 lines of
   code. Shorter than the first head, still one part per unit (the first review's
   S11). Q2/Q8. sure.

9. **The fillet joint row pins two paths at once.** NOTE 3.
   `crates/sweep/tests/rest_nested_strut.rs:378-399`. Q3. likely.

10. **The wedge ignores `R`'s height.** `injective.rs:14637-14655`. The rectangle
    the zero was named on is thrown away for a parallelogram as high as `k·reach`
    and twice as long at its top. A region clipped to both would be tighter. Q7.
    unsure.

11. **The 20° row's doc misstates its own mechanism.** MINOR 1.
    `injective.rs:66927-66929`. Q5. sure.

12. **`tie_between` still reads no ends** (`injective.rs:16022-16038`, read by
    `tied_apart` at `:2227`). The fix pass moved `present_vertex_corner` to
    `LensVertex::tied` and left the other reader as it was, which it disclosed
    ("not changed here"). The first review's NOTE 1 shape (a closed curve's other end
    matched) is possible in `tied_apart` too. Outside this PR's change; named as the
    class's remaining instance. Q1. unsure.

## Time

- Waiting on the build slot: none (free when asked).
- Building locally: 1 min 50 s (`cargo check -p topo --lib --profile test`, to
  type-check the probe rows; no test binary built locally).
- Waiting on hosted CI: about 3 h 0 min of wall clock (04:07 to 07:08 UTC), most of it on the six whole-slow-set probes (sweep's test step alone ran 2 h 21 min at the head and 2 h 52 min at the base; both ran to the end); the four row probes took about 10 min each and ran inside that span.
