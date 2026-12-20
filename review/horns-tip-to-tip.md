# Review: horns-tip-to-tip (PR 9617), DUAL unit, letter M

Frozen head reviewed: `2a475dc84f` (base main, merge-base `bba16986e5`).
Read in full: the style lane, `CLAUDE.md`, the program, the row, the PR body,
the implementer brief, the diff, and PR 9614's diff (read, not reviewed).

**Verdict: APPROVE-WITH-FIXES.** 1 MAJOR, 4 MINOR, 6 NOTE. The MAJOR's fix blocks the merge.

I could not build a face point outside the wedge, by argument or by probe. The
fixes owed are to the evidence, the pins and the prose, not to the reading.
The slow set was not run at the head, and run there it has one row this diff
turns red: `rest_nested_strut::a_horn_and_a_sector_at_a_fillets_joint_are_parted_in_every_pose`,
whose two pinned `Interval` refusals now embed (MAJOR 1). The moved verdict is
Uncertified to Embedded on a pair the row itself calls parted, not Crosses to
Embedded. Besides that: the PR's hosted measurements were taken on a different
`present_vertex_corner` than the head's, one doc sentence is false as written,
and two disclosed deviations have no schedule.

## Probes I ran (all MEASUREMENT ONLY, hosted `probe.yml`, `--profile ci`)

| branch | commit | what | run | result |
|---|---|---|---|---|
| `embedcorner/review-horns-tip-to-tip-probe-rows` | `323b1f8993` | head + my probe rows in `lens_reading_rows` (`review_probe_holds`, `review_probe_tally`) | 50552903542 | `review_probe_holds` passes; the tally row is red by design (it prints) |
| `…-probe-m4` | `a7832b01fb` | the same + mutant M4 (`second.is_none()` dropped from the wedge's guard); `review_probe`, `lens_reading_rows`, `presentation_rows` | 50552905577 | 533 of 534 pass; only the tally row is red |
| `…-probe-gate` | `80cb15d148` | the frozen head merged into the implementer's gate measure `05785eaeaa` (clean merge) | 50552860148 | gate witness and the sweep row at both scalars pass |
| `…-probe-slow-topo`, `-slow-sweep`, `-slow-ec` | `2a475dc84f` | the slow set alone (`-E 'not default()'`, `--ignore-default-filter`) of topo, sweep, editor-core at the head | 50552862570, 50552864637, 50552866863 | topo: 432 run, 12 red, all 12 red at the base. sweep: 1467 run, 19 red, 18 red at the base, **1 red by this diff**. editor-core: 777 run, 19 red, all 19 red at the base (claim 4) |
| `…-probe-base-ec` | `bba16986e5` (the merge-base) | baseline for the slow reds main's nightly 50448586029 (`819bd42a26`) does not list: 9 editor-core rows, 2 sweep rows, 4 topo rows | 50561110518, 50562751146, 50564850789 | every one red at the merge-base with the same values, except `rest_nested_strut::a_horn_and_a_sector…`, which passes there |
| `…-probe-strut` | `d743586b4d`: head, the fillet joint row printing its `Interval` cells; `048106732e`: the same + mutant restoring main's `Some(Sign::Negative) => Structural` arm | 50563464871, 50564098654 | head: as built and a hundred units out read `Embedded` (pinned `AtJoint`). Mutant: both read `AtJoint` again |

The probe rows are in `crates/topo/src/injective.rs` on the `-probe-rows`
branch, after `a_horn_whose_arc_leaves_a_rounding_off_its_line_is_read_from_its_tie`.

## Claims

### 1. Every face point of a horn's cell at a vertex alone lies in the wedge: HOLDS (confidence: high)

By inspection, and DEMONSTRATED on a family.

The argument I checked, independent of the doc's:

- The frame is orthonormal up to scale (`toward_face` is `left_turn`, so
  `|bv| = |a|`, `a·bv = 0`), so the slope `k` read in `lin`'s frame is the
  slope the map `b = run + k·bv` presents.
- The parallelogram `s, t ∈ [0, L]` holds `{0 ≤ y ≤ k·x′, x′ ≤ L}` whole.
- `walk_from_vertex` reads only pieces whose enclosure meets `R`, and `gone`
  refuses any piece that meets `R` after one that did not. So `O ∩ R` is one
  run from `V` on which the run along the line is strictly positive: a graph
  over the line. Where `O` leaves `R` through its top at `x₀`, every point
  of `R` past `x₀` stands no higher than `O(x₀) ≤ k·x₀`. A piece the walk
  halves updates `k` only on the halves it signs, and every half meeting `R`
  must be signed or the walk is `Unread`.
- With `beside` empty and no second corner, the edges in reach are `E` and
  `O`. A slit `O` (the face on both its sides, which would break "the face
  lies under `O`") cannot reach the wedge: the loop must leave `V` by a third
  edge, which is a wall beside.
- "Cut or not": where the zero is `V` because the cell's reach ends at `V`
  without the cut, guard (1) was never asked. `rise_from_vertex`'s own run
  sign replaces it (mutant M6 pins it). Where `R` lies wholly on the far side
  of `V` from `E`, the face's part of the cell is within the band of `V`, and
  the wedge, which holds `V`, holds it.
- The consumers of a `Zero::Point` presentation are generic in the affine
  map: `clip_to_cell` inverts by the determinant, `corner_axes` reads
  `leaving` each side, and `present_quadrant` already mints maps whose axes
  are not square. `wedges_apart` only chooses a plane; `sign_on` decides.

Probe (`review_probe_holds`, run 50552903542): 60 corners at a vertex alone,
`O` a circle leaving `V` at 0° (tied, radius 0.5 and 2), 5°, 20°, 45°, 70°,
85°, bending away from `E` and toward it, in six cells (the row's own; `V` a
corner of the cell with no cut; a thin cell `O` leaves through the top; a
tall cell; a cell so narrow `O` leaves through its side). 58 are read as
wedges; every sampled face point lies in what is presented (worst 1.7e−18).
The two not read as wedges are the 85° curve in the two tall cells, where it
turns back over the line inside `R` and the run's sign refuses.

### 2. `rise_from_vertex`'s `k` bounds `O`'s height over run everywhere in `R`: HOLDS (confidence: high)

By inspection; mutants M5, M6, M7 in the PR's table pin it from below.

- The run's sign is `enclosure_sign_as` (`Margin::sign_of`, no band): a
  definite `Positive` or nothing. It is decided.
- The ratio is `Interval / Interval` with the divisor's lower end strictly
  positive, and its upper end is taken: no `f64` division. Cauchy's theorem
  needs the two rates at one parameter; the quotient of the two boxes over the
  piece holds that. A rate the row does not have is the whole line, so the
  ratio is not finite and the read is `None`.
- Near `V` the run does not go to zero on a horn (the rate along the line is
  the curve's speed). Where it does (a curve leaving square to the line, a
  parametrisation with zero speed), the sign is not decided and there is no
  wedge.
- A curve whose start lies off the cut `R` and that never meets it yields
  `Walked::Holds` with `k = −∞`, which `k.is_finite() && k > 0` refuses.

Probe: thin sectors `[φ, φ+1°]` against the horn in its cell
(`probe_sectors`). The sector crosses the horn's curve inside the cell exactly
where `φ < 2.87°`. Parted from 7° up; never at 6° or under, in either loop
order. No overlapping sector is parted.

### 3. A tied corner whose side `B` reads Negative is never truly reflex beyond the band: FALSIFIED as stated; no unsound certificate found, but the change moves a pinned verdict (confidence: high)

DEMONSTRATED (`probe_reflex` in run 50552903542's tally). See MINOR 1.

- A tie says the two edges leave `V` along one ray. That leaves two corners:
  the horn (interior angle 0) and the corner of a full turn (the face all
  about `V` but the horn between the edges). The second is truly reflex and
  tier 3 ties it just the same.
- The full-turn corner with its circle turned `−1e−15` reads Negative. At the
  head it answers `Local(None)`; with the tie removed (main's arm) it answers
  `Structural(Vertices([11v1]))`. The line's reading after it is `Local` too
  (`lens_leaves` refuses a tie parting off the face), so the corner is read at
  no depth and is now typed `Local`, never `Structural`.
- On this probe no certificate moves: `Local` is always sound, and the reading the corner
  falls through to has its own guards. Before this change the same corner was
  `Structural` only when the rounding fell that way (`+1e−15` and `0` read
  `Local` on main's arm too), so the typed refusal was already luck.
- The change is not without effect on verdicts elsewhere: at a fillet's
  tangent joint it turns two pinned `Uncertified` cells `Embedded` (MAJOR 1).
  `Local` lets the walk go deeper; what certifies there is the ordinary
  reading, so I count this as reach, not as an unsound certificate.
- `tie_between` reads the tie of the corner's own two edges at this `V` by
  key. It does not read `Tie::ends`. See NOTE 1.

### 4. No body's verdict moves from Crosses to Embedded: HOLDS on what was run (confidence: likely); the coverage claim is FALSIFIED, one pinned verdict moves Uncertified to Embedded (MAJOR 1)

Coverage the head actually has:

- **At the head `2a475dc84f`:** `gate ok` green. `test (kernel)`: sweep, topo,
  test-utils, gate-features, 8403 passed, 2357 skipped (the slow set). `slow
  set (the tests this diff adds or edits)`: 8 rows, among them the sweep row at
  both scalars. `closure tests`: 5776 passed, 1458 skipped.
- **Not at the head before this review:** the slow set, beyond those 8 rows.
  The PR's probe of editor-core and sweep (run 50542726437) is at
  `8e968c1182`, on the default set only (2490 skipped), and on a different
  `present_vertex_corner` (MINOR 2). Its run 50541939093 is filtered to 154
  rows.
- **This review:** the whole slow set of topo, sweep and editor-core at the
  head, ε default (runs 50552862570, 50552864637, 50552866863). 2676 rows run,
  50 red. 35 of the 50 are red in main's nightly 50448586029. Of the other
  15, I ran each at the merge-base `bba16986e5`: 14 are red there with the
  same message and the same numbers (the `dual_slots*` stack overflows, the
  `revalue_corpus` counts `(2629, 4089)` and `(3348, 3563)`, the
  `torus_ring_rows` winding records, the needle cavity's shell number,
  `pi_seam_and_kiss…a_rim_offset_inside_the_zero_band…`). None of the 14
  names an embedding verdict.
- **The one row this diff turns red:**
  `rest_nested_strut::a_horn_and_a_sector_at_a_fillets_joint_are_parted_in_every_pose`
  (`crates/sweep/tests/rest_nested_strut.rs:407`), green at the merge-base
  (run 50562751146), red at the head: `Interval, AsBuilt: Embedded`, pinned
  `AtJoint`. Printed cell by cell (run 50563464871): `Interval` as built and
  a hundred units out both read `Embedded`; the other three poses and every
  `f64` cell are unchanged. With main's Negative arm restored on the head
  (run 50564098654) both cells refuse `Uncertified { a: 9v3, b: 11v5,
  shared: Vertex(18v1), arm: Departure }` again. So the second change (tied
  corner, Negative side, `Local`) moves it, not the wedge.
- No verdict I ran moves from a refusal of a truly crossing pair to
  Embedded. The moved pair is one the row's own doc and its `f64` cells call
  parted. I did not re-derive that the two faces are parted beyond reading
  the row's construction (they share the joint alone). ε 1e-6, 1e-9 and
  1e-12 rows of the slow set were not run at the head by anyone.

### 5. The gate witness fails without the fix and passes with it; is the measure fair? HOLDS, and re-measured at the head (confidence: high)

DEMONSTRATED.

- The implementer's two measure branches differ in `injective.rs` alone
  (`git diff 05785eaeaa 2be169c891`: one file). The baseline's
  `present_plane_corner` and `present_vertex_corner` are main's, byte for
  byte; the measure's are `8e968c1182`'s. The eight conflict resolutions sit
  in the merge under both, so they cancel.
- The measure was taken at `8e968c1182`, not at the head (MINOR 2). I merged
  the frozen head into `05785eaeaa` (clean; the two functions are then the
  head's, byte for byte) and ran it: run 50552860148,
  `verbs_germarms::a_bar_tangent_to_the_wall_answers_at_its_closed_forms`
  passes, and so does the sweep row at `f64` and at `Interval` under the gate.
- The measure's base is `embedgate/main-into-gate-1217`, which holds
  `origin/embedgate/gate`'s tip `10dca666b7`.

### 6. The sweep row certifies the pair at both scalars in all five poses, and M2 reds it: HOLDS (confidence: high)

- At the head: the slow-set job of `gate ok` ran
  `a_bar_tangent_to_a_pipe_is_read_at_its_horns_at_f64` and `_at_interval`,
  both green. The row asserts the whole body and each of the 91 pairs
  `Embedded` in each pose, and still asserts `across == 40`.
- M2: branch `…-mut-wedge` `3ed2bb8116` is `8e968c1182` with
  `wedge.filter(|_| false)`; run 50541969469 reds the row at both scalars.
  The wedge's code is unchanged from there to the head.
- M1 as hosted (`2eefc8e5b2`, run 50541967619) deletes the early return
  `8e968c1182` had, not the head's Negative-arm guard the PR's table
  describes. The two are the same on a Negative reading, so the red stands.

### 7. M4 survives; is keeping `second.is_none()` correct, and is it a test gap? Evidence: honest scope, not a test gap (confidence: likely)

DEMONSTRATED on a family, argued beyond it.

- Under M4 (run 50552905577) 20 corners with the line's far end in the cell
  read as a second corner are all presented as wedges: `O` at 0° (the tied
  horn closed by `O′` square to `E`), 20°, 45°, 70°; `O′` a line at 20° to
  120°; two cells. Every sampled face point lies in the wedge. All of
  `lens_reading_rows` and `presentation_rows` pass under it too.
- Why no face escapes: `O′` and `E`'s far end only take face away. The face
  in `R` is still under `O` wherever `O` is in `R`, and past `O`'s exit
  through the top it stands no higher than the exit. `O′` bounds it further
  and never from above `O`.
- So the guard is not load-bearing for soundness on anything I could build,
  and no row can red a mutant that presents only true supersets. Keeping it
  is correct as conservative scope. What it costs is liveness on a line so
  short that the floor's cell holds both its ends. The doc should say that
  plainly (NOTE 2), and the brief's "every guard your soundness argument
  names, each with a mutant and a red row" is not met for this one: the
  argument names it and nothing pins it.

### 8. Interaction with PR 9614: HOLDS (confidence: high), with one prose hazard

- 9614 relaxes the cut's guards (2) and (3). The wedge does not read the cut's
  guards: it asks `beside.is_empty() && second.is_none()` itself, on the zero.
  With both merged, a corner cut under 9614's relaxed guards with a wall beside
  or a second corner is `Zero::Point` and is presented as the rectangle, as
  9614's rows expect ("each is the quadrant at `V`").
- Every premise the wedge needs is in its own guard and in
  `rise_from_vertex`'s walk over the cut `R`. None is borrowed from the cut.
- The conflict is textual: both edit the doc comment of `present_plane_corner`
  and add rows in `lens_reading_rows`.
- Hazard (MINOR 4): the wedge's doc says it applies "where the zero is that
  corner and guards (2) and (3) hold". 9614 rewrites what (2) and (3) say. After
  both land, that sentence reads as "walls beside past `V`'s line, a second
  corner past it" and is false of the code.

## Findings

### MAJOR

**MAJOR 1. The diff turns a slow-set row red, and the PR does not know it.**
DEMONSTRATED (runs 50552864637, 50562751146, 50563464871, 50564098654).
`rest_nested_strut::a_horn_and_a_sector_at_a_fillets_joint_are_parted_in_every_pose`
pins `Interval` as built and a hundred units out at `Pinned::AtJoint`
(`crates/sweep/tests/rest_nested_strut.rs:399`), the refusal filed as the open
P1 `work/embedcorner/a-horns-line-read-from-both-ends-keeps-its-reach-past-a-vertex-alone.md`.
At the head both cells read `Embedded`. The horn there lies between the line
`x = ±1` and the fillet arc tangent to it, so its corner at the joint is a
tied corner; `present_vertex_corner`'s Negative side now answers `Local`
where main answered `Structural`, and the walk goes on to a depth where the
pair is parted. The row is in the slow set, which the PR's CI and its probes
did not run at the head, so the PR body's verification does not see it. The
row's doc (lines 380 to 388), its pin, and the P1 file's "At `Interval`, as
built and a hundred units out, guard (3) fails … the pair refuses" all
describe behaviour the head no longer has. Whether the P1 is closed by this
or only this body's two cells is not shown: the file's own account (the root
cell holds the far corner, `second` is `Some`) is not the mechanism that
moved, and I did not trace the new path past the attribution mutant.

### MINOR

**MINOR 1. The doc of `present_vertex_corner` states a falsehood, and a truly
reflex tied corner lost its typed refusal.** DEMONSTRATED.
`crates/topo/src/injective.rs:14889-14894`, `:14958`. "A corner tier 3 tied is
reflex by no rounding" is false of the full-turn corner, which is tied and
truly reflex. The probe reads it `Local` at the head and `Structural` on
main's arm (claim 3). Consequence: liveness and cost only; such a cell is now
split to the floor instead of refused at once. Owed: the sentence corrected to
say what is true (the *side's reading* is a rounding either way; the corner
may be the horn or the full turn, and the line's reading refuses the second),
and either a row pinning the full-turn corner's answer or a filed row for it.

**MINOR 2. The PR's hosted evidence was taken on a different
`present_vertex_corner` than the head's.** DEMONSTRATED (`git diff 8e968c1182
2a475dc84f`). At `8e968c1182` a tied corner returned `Local` before its side
was read. Commit `0e558b4427` moved the tie into the Negative arm, so at the
head a tied corner whose side reads Positive goes on to `present_quadrant`.
The gate witness (run 50542653118), the editor-core and sweep probe (run
50542726437) and both hosted mutants are at `8e968c1182`. The PR body reports
them beside the head without saying so. Re-measured here: the gate witness and
the sweep row pass at the head (claim 5), and the default sets are green at the
head. Owed: the PR body corrected.

**MINOR 3. Two disclosed deviations are unscheduled, and one guard is
unpinned.** BY-INSPECTION.
- `second.is_none()` on the wedge: the PR calls it "a design question for the
  reviewer, not decided here". No `work/` row holds it. Evidence for the
  ruling is under claim 7.
- "`present_vertex_corner`'s Positive arm still presents a tied corner's
  quadrant when a rounding reads it on the face's side … Not this unit, and
  liveness only." No row. It is also the arm MINOR 2's change opened.
- The editor-core refusals "beside it" in the unit's row were measured on
  2026-12-17 and not re-taken after the fix; the PR does not say whether any
  moved.

**MINOR 4. The wedge's doc cites the cut's guards by number, and PR 9614
renumbers their meaning.** BY-INSPECTION. `injective.rs:14354-14355`. Whichever
of the two lands second must restate the wedge's condition in its own words
(no wall beside, no second corner), or the doc will claim the wedge is read
with walls beside. The code is right in both orders.

### NOTE

**NOTE 1. `tie_between` matches a tie by its edges' keys, not by its ends.**
BY-INSPECTION. `injective.rs:15995-16011` against `LensVertex::tied`
(`:16034-16066`), which does read `Tie::ends`. A closed curve with both ends
at `V`, tied to the line at one end and leaving reflex at the other, would
have its reflex end excused by the other end's tie. The answer is `Local`
where `Structural` was meant: liveness only, on a shape no row builds.

**NOTE 2. `second.is_none()` is scope, not a premise the soundness needs.**
The doc's "nothing else in reach bounds the face" reads as a premise. Under M4
nothing escapes (claim 7).

**NOTE 3. The wedge inherits the vertex's concession on a slanted side.**
BY-INSPECTION. The face may stand above the rising side by `O`'s start gap,
which `on_vertex` decided within the band. A partner sector whose lower ray
lies just above the `k` ray is then parted from a face that could cross it by
that gap. This is the module's standing "the vertex" concession (each dropped
point is within the gap of `O`), the same one the quadrant makes along the
line; it is not new, but the module docs' list does not yet name the wedge
among its readers.

**NOTE 4. A near-vertical `O` gives a `k` with no cap.** BY-INSPECTION.
`k` need only be finite. At 85° the probe's wedge has `k` near `tan 88°`; a
curve nearer the vertical gives a parallelogram many times the cell's size.
It stays a superset. What it costs is the bound any curved separator's reading
takes over the presented region, which the rectangle kept to the cell's
height. The slow set is where that would show (claim 4).

**NOTE 5. The PR body says run 50541939093 "passed on hosted".** The run
concluded `failure`: 153 of 154, the one red
`coincident_line_wedges::asymmetric_keels_subtract_as_a_valid_slit`, which is
red on main. The sweep row in it passed at both scalars, as the body says.

**NOTE 6. An untied curve leaving `V` at `1e−15` rad onto the face's side is
read as a convex corner and now as a wedge.** DEMONSTRATED (tally: "anti false
dip −1e−15 tied false: presented, wedge true"). It is `leaves_line`'s sign off
an enclosure with no band, unchanged by this PR; the wedge is sound there
given the geometry as stored. Recorded because the PR's own argument is that a
`1e−15` reading is a rounding's.

## Corrections to the dispatcher's claims

- The brief's claim 4 asks me to check the coverage the head has. The head's
  coverage did not include the slow set, and the slow set has a row this diff
  turns red (MAJOR 1). The second change is not "liveness only" in effect: it
  moves a pinned verdict of a real body from Uncertified to Embedded.
- "editor-core and sweep were probed at `8e968c1182`": true, and
  `8e968c1182`'s `present_vertex_corner` is not the head's (MINOR 2). That
  probe ran the default set only.
- The brief's second bullet says the Negative side "gives `Local`, not
  `Structural`, when tier 3 tied the corner's own two edges (`tie_between`);
  the claim is that tied edges leave `V` along one ray, so a reflex reading
  there is a rounding". The reading is a rounding; the corner need not be
  (claim 3).
- The sweep row's module doc describes the wedge as "between its line and its
  arc's chord". The code's wedge is under the greatest tangent slope, about
  twice the chord's on a circle (Style 3).

## Style

Exercised: Q1 (prose sweep and a data sweep over 14,250 to 16,700 and the
touched rows), Q2, Q3, Q4, Q5, Q6, Q7. **Q8 not done as written:**
`injective.rs` is 69,605 lines. I read lines 14,260 to 16,640 nearly whole,
the `Presented` impl, `wedges_apart`, the `Zero::Point` consumers and the
touched rows: about 3,500 lines, not the file.

1. **`rise_from_vertex` is a third walk of `O` from `V` in one call, and its
   run sign is guard (1) again.** `injective.rs:14665-14690`, `:14569-14583`,
   `:14518-14527`. `present_plane_corner` now walks `O` by `leaves_line` or
   `lens_leaves` (off the line), by `leaves_line` on the line's axis (the
   cut's guard 1), and by `rise_from_vertex`, whose first check is the same
   rate at the same funnel site over the cut `R`. Two spellings of "the run
   along the line is strictly away from `V`". Q1. likely.

2. **`tie_between` and `LensVertex::tied` are two readers of one fact that
   have drifted.** `injective.rs:15995`, `:16034`. One reads `Tie::ends`, one
   does not (NOTE 1). A third lookup is at `:19992`. Q1. sure. Plausibly a
   class: every `.ties.get(` site.

3. **The sweep row's doc says "the wedge between its line and its arc's
   chord".** `crates/sweep/tests/a_bar_tangent_to_a_pipe_is_read_at_its_horns.rs:18-19`.
   The wedge rises at the greatest tangent slope the walk reads. A chord wedge
   would be a different (tighter, convex-only) reading. Q5. sure.

4. **`cut_at_vertex` no longer reads what its doc says.**
   `injective.rs:66841-66846`. Its doc is "its reach along the line ends at
   `V` on `E`'s side (0 where the line leaves `V`, 1 where it arrives)". A
   wedge always returns `x = (0, L)` and `Zero::Point(XLo, YLo)`, so the first
   arm matches every wedge, cut or not, and the `XHi`/`1.0` arm is dead for
   one. Rows that assert "cut" now assert "a wedge or a cut". PR 9614 adds
   three more uses. Q4. sure.

5. **Rows still say "the quadrant" of a wedge.** `injective.rs:66424` ("the
   quadrant at V", in `a_horn_off_a_shared_line_…`, which still passes because
   `x.0 == 0.0 && y.0 == 0.0` holds of a wedge by coincidence), `:67134` ("off
   the horn's quadrant: parted", now beside a 10° to 80° sector that is inside
   the quadrant). Q4. sure.

6. **`a_horn_off_a_shared_line_is_read_from_its_tie_…` can no longer tell a
   wedge from a quadrant.** `injective.rs:66420-66425`. Its match is
   coordinates a wedge and a cut rectangle share. Q3. likely.

7. **`coplanar_at_v` is `horn_against_sector`'s body again, and `horn_along`
   is `horn_piece` again.** `injective.rs:67196-67231` against `:67045-67096`;
   `:67147-67192` against `:66330-66356`. Both copies are self-declared ("as
   [`horn_against_sector`]'s do", "`ray` `+1` with keys 1 and 2 is
   [`horn_piece`]"). Q1. sure.

8. **The read closure in `rise_from_vertex` ignores the order it is asked at.**
   `injective.rs:14674-14685`. The comment says so. The walk then asks the
   piece at `V` twice for one answer. An earlier first-order-only guard was
   removed as an equivalent mutant; what is left is a parameter the callee
   discards. Q7. likely.

9. **The wedge's `y` extent is spelled `x.1 - x.0`.** `injective.rs:14635-14636`.
   It is right (the rising side is as long, in run, as the reach along the
   line), and it reads as a slip. Q7. unsure.

10. **`rise_from_vertex` is a new reader at `self_intersection_corner_departs`
    and the hand-kept tables of that site's readers do not list it.**
    `docs/predicate-dimension-audit.md:831`,
    `work/embed/five-more-injectivity-margins-are-levered-at-a-cell-of-the-sweep.md:29-33`.
    The site's own doc (`injective.rs:11868-11877`) describes a side off a
    line or a graph; the run along the line is a different quantity, as guard
    (1) already was. Q4. likely. A class: every site constant against those
    two tables.

11. **The wedge's doc paragraph is 25 lines for 28 lines of code, and the
    `present_plane_corner` header is now 87 lines in four bolded parts.**
    `injective.rs:14311-14376`. One part per unit, as Q8 warns. Q2. sure.

12. **The module docs' list of ε concessions names the readers of "the
    vertex" and does not name the wedge.** `injective.rs:193-200`. The wedge's
    own doc claims the concession. Q4. unsure.

13. **The fix for "a corner's side signed off an enclosure with no band typing
    `Structural`" leaves the same shape in the arm beside it.** The PR's sweep
    names it (the Positive arm, and two curved-chart readers) and files only
    the curved-chart half. This is the lane's "does the fix mint or leave a
    fresh instance" question; it leaves one, disclosed, unscheduled (MINOR 3).
    Q6. sure.

## Time

- Waiting on the build slot: none (free when asked).
- Building locally: 2 min 7 s (`cargo check -p topo --lib --profile test`, to
  type-check the probe rows; no test binary built locally).
- Waiting on hosted CI: about 2 h 55 min in all. Probe rows, M4 and the
  gate merge: about 20 min. The three slow-set runs: 23:18 to 01:18 UTC (the
  topo run took the full two hours; sweep 95 min, editor-core 72 min).
  Baselines at the merge-base and the two fillet-joint probes, partly
  overlapping the slow runs: 00:45 to 01:35 UTC.
