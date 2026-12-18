# Second delta read of PR 8333 (`oneround/link-departure`), scoped to the second fix pass

Frozen head read: `63c0e8dffd9b4b653ac259bdff9868faaaaa74bf`, detached, in worktrees of my own; read as it is, not merged with main. Earlier reports: `report.md` (on `09db691351`), `delta-report.md` (on `4f8e88c5a0`). Base for every comparison: `2417cd6b9a`.
Isolation: I read the orchestrator's message, the fix list `briefs/link-departure-fix-2.md` and `briefs/link-departure-delta/rows.md` on `oneround/briefs` (both named to me), and the PR body. The fix list is the adjudicated union, so it carries the other reading's findings in the orchestrator's words; I read nothing else of the other review: no review branch, scratchpad, CI artifact or PR comment.

## VERDICT: APPROVE-WITH-FIXES

No MAJOR. Both MAJORs of the second fix list are fixed and pinned, nothing the base decided refuses on my four measurement sets outside the class Ev has already approved, and the pass introduced no defect I could find or provoke. What is left is two unpinned readings of one function and two filed rows.

## Findings

### MINOR

**E1. A parity arc's clearance is still not pinned at both bounds.** `crates/topo/src/link/picture.rs` `Dir`'s `clears`; `crates/topo/src/link.rs` `metric::Distance::of_chord`. Two one-site mutants survive topo's `ci` set (5,029 tests): `clears` reading its chord from below at both sides, and the chord's first end from below at both sides. They are the fix list's MINOR 2 items "`clears` from below alone" and "a chord's first end from below at both sides"; the other seven of that list are now red. The differential taken into the suite does not reach it because a chord only fails to clear between nearly opposite directions, which a convex cone's probes rarely are. Confidence: sure. Small: a clearance read too short refuses more, and read too long is the only unsound direction, which is the first mutant.

**E2. Two properties are filed, not pinned** (accepted as scheduled follow-ups, restated so they are not lost): `second_order::parts` with its arm not lowered to the bound's (survives; `parts-with-the-arm-not-lowered-has-no-body-that-tells-it-apart`) and `second_order::kind` at its first end's arm (survives; `a-lens-kind-at-its-first-ends-arm-has-no-row`). On MINOR 3: the lane wrote a filed issue, not a test, so there is no row to go red. Its argument closes the case it states (where `first_order` reaches `parts` for a bound `r`, the parting it charges is `r`'s own side reading, already read Zero at `r`'s extent) and says itself what it does not cover (two short bounds of different units on a long `r`'s ray). I accept it as an honest open item and not as a proof of unreachability. Confidence: likely.

### NOTE

**E3. The `closure` run's red is main's, not the unit's.** Run 48916752906, job `closure tests (outside the gate)`: 8,701 tests, 1 failed, `pncad::all the_north_star_audit_has_a_row_for_every_tour_stop` ("north-star audit has no row for: …"). It reads the tour and a docs page; `git diff 991ad00ba9 63c0e8dffd` touches nothing under `crates/pncad`, `docs` or `demos`. The job also reports no fast-set test over its bar. Confidence: sure.

**E4. One more body of the approved class, on a seed nobody had used.** My third battery finds `Arc#394` (both placements) going `Crossing → Unread(InBand)`. Traced on the head: the deciding reading is `link_plane` at `−9.41e-9`, the arc's tangent (a direction of the wall's half plane, at the face's reach 1.503) against the plane through two box edges whose normal stands `6.26e-9` off square to it; at the base's rim (×1.0932) that is `1.029e-8`, past the escalation. Same mechanism as Arc #157, the class stated on PR 8972. It holds when the other two box edges are scaled by 10 or 100 (the plane's normal does not move), goes away when the tiny lift is zero, and the base itself refuses when that edge is ten times longer. Confidence: sure.

**E5. Is the refused class geometry someone writes naturally? No, in my judgement.** A body lands in it only when a half or whole tangent plane's reading falls in the top 9% of the band, between `escalate / 1.093` and `escalate`: a tilt of about `6e-9` rad against a 1.5 m face in the two bodies I traced. Geometry written by hand or by exact construction has that tilt at zero (decided on both) or far above it (decided on both); a tilt of that size is computed noise, and a band that is already "too close to tell" just below it. The class widens an existing refusal by 9% at its upper edge; it does not refuse a kind of body. Frequency on my sets: 4 of 12,360 bodies generated to sit near the band. Confidence: likely.

**E6. Source walks.** Of the 21 slow walks I have run each round, on the clean head: 16 pass, 5 fail. Four are the inherited ones the PR body now lists. The fifth, `live::tests::the_public_surface_door_is_read_only_outside_the_crate`, names `crates/topo/src/one_record_rows.rs`, a file of main's that the unit does not touch; the unit's own site of that kind is what its last commit fixed. Both recourse rosters pass. Confidence: sure.

**E7. Gates.** `scripts/run-gates.sh` exits 0 with `GATE_BASE=991ad00ba9` (the head's own merge base). With `GATE_BASE=origin/main` (today's main, which the PR conflicts with) it exits 1 on ratchets raised in files the unit does not touch (`boolean/join.rs`, `boolean/slit.rs`, `geom-brep/src/implicit.rs` and others): main's drift, for the lane's merge to settle. Confidence: sure.

**E8. The reflex-corner class is still unmeasured.** The lane built a fixture (256 darts) and reports that the base rests none of them, so the fixture does not reach the question; it is filed (`a-reflex-corners-turned-rays-read-at-the-lesser-bound`). `Dir::corner_turned` reads those rays at the lesser of the two bounds, which is what the base did with its points, so I expect no move; I did not build a fixture either. Confidence: unsure.

## 1. The second fix list, item by item, against the code

| item | on `63c0e8dffd` |
|---|---|
| **MAJOR A** (mine): one parity reach | **fixed.** `REACHES = [Near, Out]`; `Out` carries an end to the greater of the probe's extent and its own (`arc_extent`), as the point picture's reference does. The reader that walks the reaches is the shared one, so `Out` is taken only where `Near` read nothing. `Thorn#231` and its ten variants read `Rest`, as the base. Pinned: reverting to one reach, or making the far reach the near one, turns `a_corner_in_a_thorn_with_edges_3e5_apart_rests_as_the_base_read_it` red. |
| **MAJOR B.1**: an edgeless face | **fixed, soundly, for a sphere and a torus.** `cover::carrier_far_point`: a sphere's `c + (c − p)·r/|c − p|`, a point of the sphere; a torus's point on the tube circle across the axis, pushed out along the line from the pivot, which stays in the pivot's meridian plane and so is a point of the torus. Each is a point of a face that is its whole carrier, so its distance is a bound from below. `None` at a pivot on the centre or the axis, and for every other kind, which fall back to the lone vertices. The spindle sheet is named and filed. Pinned: stopping at the lone vertex turns two rows red. My whole-ball family (960 bodies, the lone vertex 3, 1, 1e-2 and 1e-4 rad from the touch, fifteen tilts): 0 moves toward a refusal. |
| **MAJOR B.2**: the class that is left | **stated and counted**; my counts agree where they overlap (set (a) 2, set (b) 0) and add 2 on a new seed (E4). |
| MINOR 1 (mine): negative weights | **fixed.** `Spread::weighted` swaps the bounds under a negative weight (worked: for `w < 0` and `l ∈ [lo, hi]`, `w/lo ≤ w/l ≤ w/hi`) and refuses a weight of no single sign; `far_side` returns `None` unless the least sum, the greatest sum and the norm are each positive, so no `Lever` of non-positive length is built there. Both mutants (no swap; the least sum not asked positive) are red. |
| MINOR 2: one-site mutants | **fixed but for the chord** (E1): seven of nine red. |
| MINOR 3: `parts` | filed, not rowed (E2). |
| MINOR 4 (mine): the eight-ray panic | **fixed.** `Dir` is its sum, its `Spread` and its extent; `drawn` returns `Option`; no array, no assert. No `unwrap`, `expect`, `assert!` or `panic!` in production code of `link.rs`, `link/dir.rs`, `link/picture.rs`, `link/second_order.rs` or `link/rest/apex.rs`; every caller of `cut`, `mid`, `between` takes the `None` as a refusal. |
| MINOR 5 (mine): the `exact` flag | **fixed.** `settle_at_sides` takes the bounded things themselves (`of: &[B]`). Forcing it to read below only turns 14 rows red. |
| MINOR 6: open points as rows | **fixed**: three files. |
| MINOR 7 (mine): the red walks' list | **fixed** in the body; one more of main's has appeared since (E6). |
| MINOR 8: one-caller doors | read only: the body says the doors row holds them; I did not plant a second caller. |
| Style (mine): `spread`/`spread_at`, `lesser_of`'s four meanings, the shared body of `on_face`/`ruling`/`at`, `cut`'s clamp | fixed: one `spread`; `corner_turned`, `cycle_ray`, `carried_to` named for what they mint; the clamp replaced by its stated case and a refusal. `ball_of`/`near` filed. |

## 2. The fix pass itself

- **The second reach adds readings and takes none away.** By construction (the shared ladder over `R::REACHES`) and by measurement: on sets 1 to 4 it moved `Thorn#231` to `Rest` and nothing toward a refusal.
- **`Dir` as its sum and spread is consistent at every mint.** `one` sets `v` to the unit, the spread to `1/reach` at each bound and the extent to the reach, which is `|v|/spread`; `of_departure`, `on_face`, `ruling`, `corner_turned`, `cycle_ray` and `carried_to` all go through it; `drawn` sums both linearly and recomputes the extent. The two differentials now in the suite (`dir_fuzz`: every ray at its own exact reach; every reach within `[l/3, 3l]`) pass, and the second kills the mutant that reads a turn's reaches from below at both sides.
- **MAJOR B.1** as in the table. A face's surface is read through its resolved view, not the public door.
- **MINOR 1**: no non-positive `Lever` from `far_side` on any path I can find; a weight's sign picks the right bound.
- **MINOR 4**: no panic on a geometric path in the link.
- **The merge of main**: `git diff --name-status 991ad00ba9 63c0e8dffd` adds only the unit's own files (ten under `link/`, the work rows); nothing main deleted comes back. Outside its own files the unit touches `geom-brep/src/extent.rs`, `lib.rs`, the two `recourse_roster.rs`, one line of `bound_side.rs` and `cover-kind-match.readers`. Rosters pass; gates pass against the head's merge base (E7).

## 3. The batteries, both directions, base `2417cd6b9a` against the head

| set | bodies | toward a refusal | decided to decided | toward a decision |
|---|---|---|---|---|
| 1, my first battery | 3,800 | 2: `Arc#157`, `Crossing → InBand` | 0 | 45 `InBand → Crossing`, 2 `Unreadable → Crossing` |
| 2, my second (other seed) | 3,800 | 0 | 0 | 34 `InBand → Crossing` |
| 3, a third seed, other lifts and lengths | 3,800 | 2: `Arc#394`, `Crossing → InBand` (E4) | 0 | 32 `InBand → Crossing`, 2 `Unreadable → Crossing` |
| 4, a whole ball, lone vertex at four gaps, fifteen tilts | 960 | 0 | 0 | 24 `InBand → Crossing`, 1 `InBand → Rest` |

Set 3 also has 2 `InBand → Unreadable` (one refusal for another). Targeted probes on the head: the three whole-ball bodies, the twelve `Corner#135` settings and the eleven `Thorn#231` variants all read as the base. The body's counts hold where mine overlap. Not re-run: the 15,552-body tilt sweep and row D-R2 (the other reading's; the sweep is not among the brief's files, and D-R2 is inside the approved class by the body's own account); D-R1's question is what set 4 answers at every gap.

## 4. Mutants on this head

Sixteen, each alone against topo's `ci` set (`probes/mut3.py`, `probes/mut3.log`): 12 red, 4 survive.

| mutant | result |
|---|---|
| a turn, lead or side along a ray reads its reaches from below at both sides | red: `dir_fuzz::a_decision_at_both_bounds_holds_at_every_length_between` (a seeded fuzz; it killed it on the one run I made) |
| `clears` reads from below at both sides | **survives** (E1) |
| `offset` from above | red: `probe_rows::a_directions_readers_take_the_extents_the_base_drew_at` |
| `carried` is the identity | red: the same |
| `cut` at the lesser reach (the withdrawn rule) | red: the same |
| the bisector reference is a second centroid | red: the same |
| a probe weighted by the reaches from above | red: `probe_rows::an_extrapolated_meets_extent_is_a_length_bounded_from_both_sides_or_none` |
| a chord's first end from below at both sides | **survives** (E1) |
| one parity reach | red: the thorn row |
| the far reach is the near one | red: the thorn row and `probe_rows` |
| an edgeless face stops at its lone vertex | red: two whole-ball rows |
| a negative weight does not swap the bounds | red: `probe_rows` |
| `far_side` does not ask the least sum positive | red: `probe_rows` |
| `parts` arm not lowered | **survives**, filed (E2) |
| `settle_at_sides` reads below only | red: 14 rows |
| `kind` at its first end's arm | **survives**, filed (E2) |

## 5. Style, on what this pass added

Questions exercised: Q1 (`dir.rs`, the `Dir` impl in `picture.rs`, `Spread` in `extent.rs`, read end to end for a second spelling), Q3 (the sixteen mutants), Q5 (docs against code in those three), Q6 (each filed row), Q7.

1. `picture.rs`: one row, `probe_rows::a_directions_readers_take_the_extents_the_base_drew_at`, kills five different mutants (offset, carried, cut, bisector, the far reach). It is the pin for five properties under one name; when it goes red its name does not say which. likely; taste.
2. `dir.rs`: `Dir` holds `spread` and `extent`, the second derived from the first and `|v|`. `one` writes them consistently by hand; nothing but `drawn` recomputes one from the other. An invariant between two fields held by the constructors. likely.
3. `dir.rs`: `on_face`, `ruling` and `carried_to` are still one body (`Self::one(u, x)`) under three names. The names now say what is minted, which was the ask; the type still does not. sure; taste.
4. `extent.rs` `Spread::weighted` decides a weight's sign by `structure_ascends` and falls to `point_value() == Some(0.0)` for zero: three arms where the middle case (exactly zero) sets `exact: true` whatever the reach was. Correct (a zero weight contributes nothing), and worth one sentence saying why exactness is restored. unsure.
5. The dead `Dir` picture methods (`ball_of`, `near`) are filed rather than removed. Honest; one more row that lives after the unit. sure.
6. The suite's battery-derived rows now carry geometry names, not battery numbers (the thorn row). The earlier ones (`Corner#135`, `Arc#157`) keep theirs in the docs. sure.
7. `dir_fuzz`'s second differential is the only thing killing the "from below at both sides" mutant for a turn, and it draws a per-run seed. A property pinned by a probabilistic row. likely.

## Rubric (this pass)

- **Idiom and structure: 4.** `Dir` as a sum and a spread is the right representation: linear, no cap, no list; the mints are named.
- **Test quality: 4.** Twelve of sixteen mutants red, the both-bounds claim under a differential in the suite; the arc's clearance and two filed readers remain.
- **Doc and comment honesty: 4.** The body states the class with the sets it was counted on and says what it did not re-run.

## What I executed

- Four measurement sets on the head against the base: 12,360 bodies; the third and fourth also on the base.
- Targeted probes on the head: 3 whole-ball bodies, 12 `Corner#135` settings, 11 `Thorn#231` variants; `Arc#394` and seven variants on both trees, with a trace of its in-band readings.
- Sixteen mutants against topo's `ci` set (5,029 tests each).
- The 21 slow source walks on the clean head; `scripts/run-gates.sh` against the head's merge base and against today's main.
- The `closure` run's jobs and its failing job's log.

Not executed: ε other than the default; the `Interval` lane for my own bodies; sweep, verbs, pncad; the suite-wide verdict logger on this head; a reflex-corner fixture; the other reading's tilt sweep. `link.rs` was read in the parts this pass touched.
