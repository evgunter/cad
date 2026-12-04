# Delta read of PR 7262 (`oneround/turn-lever`), the fix pass T1–T19, reviewer r2

Frozen head `276693b32316e8ad58d3eae5cab6223bd9f513e9`, compared against its merge base
`f8553c3ebf` (main as the head merged it). Brief: `analysis/oneround/turn-lever-review/delta-brief.md`
at `75d8afb180`. Probes and outputs: `analysis/oneround/turn-lever/review-r2/delta/` on
`oneround/turn-lever-review-r2`. `CAD_FUZZ_SEED=0x2` on both sides of every comparison.

No other reviewer's branch or file was fetched or read. No helper was used. `oneround/sector-
departure` was not read this time.

## Verdict: APPROVE-WITH-FIXES

No MAJOR. On the head the unit still serves no verdict the merge base refused. Its sample
moves no test: geom-brep, topo and sweep at 1e-9 (`ci` profile, seed 0x2): head 10,191 of
10,191 and base 10,166 of 10,166 pass, and the only differences by name are the unit's 25 new
tests. I tried three public-door poses for a VALID body that the merge base serves and the head
refuses as a straddle (E2). I found none:
- the sketch door refuses a near-tangent flat on a circle on both trees;
- a near-full revolve is refused on both trees, at different rungs;
- a near-half revolve is refused on both trees, the base for its own reason.

That is a search, not a proof. The fixes owed are MINORs:
- three `Acts` declarations can be made false of their callers with nothing going red (DEMONSTRATED);
- `ReachBounds::below()` was narrowed, but three public routes to the same bare length remain;
- the door's `decide_past_a_zero` takes a caller's own `lower` unchecked;
- two documents still differ on "never read from one end alone".

## Findings

### MINOR

**m1. An `Acts` declaration can be false of its caller with nothing going red.**
DEMONSTRATED, sure. T3 puts "which signs are one action" in a constant declared beside each
caller (`ReachRows { acts }`). Nothing ties that constant to the caller's own `match`. I planted
five false declarations in one build (`delta/mutant-acts.patch`) and ran the full `ci` profile
of geom-brep, topo and sweep at 1e-9 (seed 0x2):

| declaration | made false | caller | result |
|---|---|---|---|
| `DIHEDRAL_WEDGE_ROWS` (control) | `ZeroAs(Positive)` | | killed (2) |
| `ENTERS_MATERIAL_ROWS` | `ZeroAs(Positive)` | Enters / Exits / Tangent are three actions | killed (1, its door row) |
| `TANGENT_SECOND_ORDER_ROWS` | `ZeroAs(Positive)` | Positive is jet-determinate, Zero under-determined | **survived** |
| `RIDER_WALL_SIDE_ROWS` | `ZeroAs(Positive)` | `slit.rs:2546`: Positive is outside, Zero reads the bend across | **survived** |
| `RIDER_WALL_BEND_ACROSS_ROWS` | `ZeroAs(Negative)` | `slit.rs:2585`: Negative is not inside, Zero on a flat floor is the coplanar gate | **survived** |

The control was killed by `a_zero_stands_only_where_the_bound_from_above_reads_zero_too` and
`a_wedge_in_band_at_its_vertices_and_past_it_at_its_faces_straddles`. In all, 10,188 of 10,191
pass. A false `ZeroAs` serves a Zero where the bound from above reads the declared sign, which
is the unit's own failure mode (a Zero served from one bound). This is the style lane's trap:
the fix that closes "the door does not know which signs are one action" does it with a
hand-kept declaration per caller, unguarded.

**m2. `ReachBounds::below()` is `pub(crate)`, but the same length still leaves the crate by
three public routes.** BY-INSPECTION, sure.
- `topo::wedge_reach::EdgeReach::below()` is `pub` and returns a bare `Lever`
  (`wedge_reach.rs:414`).
- `geom_brep::gate_at_reach` is `pub` and hands any closure the bound from below, with nothing
  holding what the closure decides there; a Zero acted on is possible (`reach.rs:345-350`).
- `geom_brep::folded_lever` is `pub` and takes any `Lever` as exact (`dihedral.rs:1219-1226`).

The body's "outside geom-brep a `ReachBounds` can only be handed to the door, a gate, or a
geom-brep reader" is true of the type, not of the length. Today's users are the listed gates. It
is a fresh instance of the unguarded reader T5 closes.

**m3. `decide_past_a_zero` is `pub` and takes the caller's own `lower` unchecked.**
BY-INSPECTION, likely. The door's shape guarantee (T6: only `Levered::{first, second}`) holds at
`decide_at_reach`. `decide_past_a_zero(rows, lower, reading, reach, band)` (`reach.rs:290`)
checks only `debug_assert_eq!(lower.sign, Sign::Zero)`, and nothing ties `lower` to
`reading.at(reach.below())`. Its one caller, the singular turn (`decision.rs:424`), hands the
walk's own Zero, decided on `period.decide` over the gap, while the door re-reads
`Levered::first(mark)`. Consistent there, but by the caller's care. Any `lower` decided by any
margin enters the door's second read.

**m4. The two docs still disagree on "never read from one end alone".** BY-INSPECTION, sure.
See E10. `decide_at_lever`'s new qualifier puts the line at "both ends known". The real line is
the reading's shape, which `reach.rs`'s module doc states.

### NOTE

- **N1. The near-full revolve: the refusal moves rung, it is not newly made** (E2, DEMONSTRATED).
  For one input through `sweep::revolve`, the base's finish refuses `LaminaWedge` and the head
  refuses at construction as `SliverRim`/`dihedral_wedge_straddle`. The recourse a user reads
  changes, and the head's is the true one.
- **N2. An undecided `cover_holds_point` keeps a cover that may be short by less than the band**
  (`cover.rs:1413-1427`). That errs toward serving a Zero, by a sub-band amount. "Taken as held"
  is not the safe direction, only a negligible one. BY-INSPECTION, likely.
- **N3. A refusal inside a lifted cover read** (`sphere_window` → `image_with_tips`) leaves the
  face its sphere's whole cover, true and looser, and stays in the escalation log of the frame that
  asked. It is the shape of the filed `reach_inversion` row: logged, deciding nothing.
  BY-INSPECTION, likely.
- **N4. `mutants.py` runs under the caller's environment and sets `CARGO_INCREMENTAL=0`.**
  Without CI's profile variables exported it rebuilds at default settings, and here it was
  OOM-killed when run beside an editor-core build. Its table is reproducible only with that setup
  said. BY-INSPECTION / executed, sure.
- **N5. The strip on a prism and the curved edge** remain served alike on main (T18's rows). I
  did not rebuild them this round.


## What I executed, and what I only read

Executed on a 4-core, 15 GB container. Each tree had its own worktree and target directory, with
CI's test-job build environment.
- **Test outcomes.** `ci` profile, geom-brep + topo + sweep at 1e-9, `CAD_FUZZ_SEED=0x2`, head and
  base. Outcomes were compared by test name (`delta/outcomes-1e-9.txt`).
- **The two unattributed hosted reds and both rosters.** Run on head and base with
  `--ignore-default-filter`. Topo's first-violation `assert!` in `names_have_doors` was made to
  print (my `patch_roster.py`, not committed to the test), and the lists were compared as sets.
- **`sym11_exact_channel_rows` on the base** (editor-core): symbolic 805 / numeric 929 / frozen 668 on the link, red on frozen 668 over 656. The head's figures are
  read off the hosted `sym instrument` job's log for this head (job 142776424954).
- **Three public-door probes for E2, both trees, at 1e-9 and 1e-12.** The sources are
  `delta/r2_flat_probe.rs` and `delta/r2_revolve_probe.rs`; the base copies differ only in how
  they print the reach.
- **One mutant of my own.** Five `Acts` declarations, combined in one build, over the full
  `ci` run above.
- **The author's mutants.** Three of the 28 re-planted with the committed `mutants.py` on the
  head:
  - `r1_minted_cover_a_union`: killed by `cover_reach_rows::a_minted_plane_faces_cover_holds_its_interior`;
  - `r1_minted_cover_first_arc_only`: killed by the same row;
  - `fold_put_back`: survives, 0 of 19 fail.

  All three match the body's table. My combined mutant of the earlier round (every Zero served
  from below) is in the author's table as `r2_every_zero_served_from_below`; not re-run.
- **`mutants.py`'s 28 anchors**, each checked to occur exactly once on the head. All apply.

Only read:
- the body, the rulings, `reach.rs`, `wedge_reach.rs`, the cover's `holds_points`,
  `minted_face_cover` and sphere arm;
- `join.rs` / `reduce.rs` / `slit.rs` / `dihedral.rs` / `enters.rs` at the rows constants and their
  callers' matches;
- `validate.rs`'s `decide_at_lever` doc, the T15 row, the analysis README, `acceptance-merged.md`;
- every `ReachBounds::exact` site outside tests, and every public route to a bound from below.

Not run:
- clippy, fmt, the doc gate, the gates;
- the per-decision recorder (a scratch patch, not committed);
- 1e-6 and 1e-12 suites;
- step-import, mesh, python;
- the head's `sym11` locally;
- 25 of the author's 28 mutants.

## E by E

**E1 (T3).** Holds as claimed at the two gates. `stands_on` (`join.rs:1243`) and `sheets_part`
(`reduce.rs:4681`) end `== Sign::Negative`, and `RIM_FACE_OPPOSED` and `TOUCH_SHEETS_PART`
declare `ZeroAs(Sign::Positive)`. In `decide_past_a_zero` (`reach.rs:303`), a Zero over a Positive
is served and a Zero over a Negative is a straddle.

No caller that acts on Zero and Positive differently declares `ZeroAs(Positive)`. Of the callers
that declare `EverySign`, two act on two signs alike but cannot over-refuse:
- the tube in `second_order_walk`: Zero, Negative and any refusal all become `Separated`;
- second order: Zero and Negative are both under-determined, and `|κ|·l²/2` is never Negative.

I have no over-refusal probes of my own to re-run; the over-refusal finding was R1's.

**Can a declaration contradict its code with nothing red? Yes** (m1).

**E2 (T11). No newly refused valid body found, and three tries are recorded.**
1. **Near-tangent flat on a circle.** A unit circle less a 0.05 gap, closed by two short legs,
   the first turned θ = 15ε off the arc's tangent, extruded 0.01. The profile is refused on both
   trees: `NonSimple { … kind: Touch }` between the arc and that leg. The sketch door treats an
   in-band corner as a touch, which bars this whole pose class at the sketch.
2. **Near-full revolve.** A profile touching the revolve axis along 0.1, legs 0.01, its far side
   a radius-1 arc, revolved by 2π − 10ε. The two planar wedge caps meet on the axis edge: their
   vertices are about 0.051 from its middle, their arcs about 2.0.
   - Head refuses at construction: `SliverRim { … predicate: "dihedral_wedge_straddle" }`, with
     margins 5.1e-10 to 2.0e-8 (1e-9) and 5.1e-13 to 2.0e-11 (1e-12).
   - The base builds the construction: the Zero at the vertices' reach is served. Its finish then
     refuses `LaminaWedge` on one edge, at both ε.
   - Both refuse. The refusal moved from the finish's lamina finding to a construction straddle.
     By PR 7948's text the base's reason ("a lamina", the slot closed within the band) is false of
     the faces, whose slot opens definitely at their extent. The head's is the right one.
3. **Near-half revolve.** The same profile by π ± 10ε.
   - Head refuses at the same `SliverRim` straddle.
   - The base gets past the axis edge, which it serves as smooth, and refuses at construction
     anyway: `DescriptionUncertified … carrier_on_surface_2` at −3.29e-9, in band, on another edge.
   - In this pose, a revolve angle off π by the straddle's window always seems to leave that
     residual in band, so the base's own refusal masks the question. Not proven.

Every curved-face variant I considered is capped by its curvature arm unless its vertices crowd
the edge. That needs a nearly closed arc, which the sketch door refuses as a touch. So the
pose class R1 and the author describe (planar faces with bulging arcs, or near-closed curved
faces) is reachable through `revolve`'s wedge caps, but there the merge base also refuses.

My verdict on the proviso: no valid body newly refused was found, after a search that reached
the pose through a public door. The T11 row's body remains invalid, as the row says.

`fold_put_back` is equivalent up to the band. `held` (`wedge_reach.rs:323`) admits a cover only
where it holds the stored vertices, or where it cannot be told apart from holding them. The
edge's own cover holds its ends. So `far(cover) ≥ below` except on an undecided hold, where the
cover may be short by less than the band. The equivalence is bought by `held`, not by the covers.

**E3 (T19).** One crate set at one ε, both sides, seed 0x2: geom-brep + topo + sweep at 1e-9.
- Head 10,191 pass of 10,191; base 10,166 of 10,166.
- Every one of the 25 differences is a head-only new test, passing: 9 `reach::tests`, 8
  `wedge_reach::tests`, 2 `cover_reach_rows`, 2 `turn_reach_rows`, `rim_face_opposed_rows`,
  `touch_sheets_part_rows`, the pole cap row and the finished-body row.

That is outcomes, not decisions. The recorder is a scratch patch, so I could not re-take the
per-decision table. Two things in `acceptance-merged.md` I checked by reading:
- An undecided `reach_fold_binds` falls through to `min(cover, cap)` (`reach.rs:174-177`), which
  is a bound from above whichever way the undecided reading went. Correct.
- An undecided `cover_holds_point` keeps the cover (`cover.rs:1413-1427`). That can let through
  a cover short by less than the band, which errs toward serving a Zero. The size is sub-band
  (see m4's neighbour, N2).

**E4 (T7 re-ruled, T8).**
- **The plane panic** (`wedge_reach.rs:333`). The stored vertices are `half.start` points and
  isolated vertices. `boundary_cover` hulls exactly those: isolated vertices by `Cover::points`,
  edges by `edge_cover_linked` with their stored ends. A plane's own cover refuses, so the face's
  cover is that hull. A miss needs a hull that drops its own input: a kernel bug.
- **Unreachable from input, by inspection.** A null edge makes `boundary_cover` refuse, which
  gives no cover rather than a panic. An unbounded plane face gives the carrier's cover, which
  refuses. I found no input route.
- **Curved faces.** A miss gives `None`: no bound from above, and the Zero is refused on its own
  row. That is the safe direction.
- **The four undecided reads kept as held.** Keeping a possibly short cover errs the other way,
  by less than the band (N2).
- **T8.** I did not plant a finished reader on an unfinished body beyond what `mutants.py`'s
  `door_*` rows do. The author's own table says only the source check kills them: the typed
  state is still observed by no behaviour, as the replaced ruling expected. The row
  `the-finished-wedge-reader-takes-no-evidence-the-body-is-finished` is filed.

**E5 (T1, T2).** `minted_face_cover` (`cover.rs:1371`) is `arcs.hull(points ∪ apex).convex()`
for a plane, cylinder or cone. On a sphere or torus it is the surface's cover kept only where
`holds_points` holds. Where it does not hold, the result is `None`: no bound from above, and a
Zero at the turn is refused (`decision.rs`).

The fold cap is a bound from above (`reach.rs:158-181`): with no cover read, the bound is the
cap; where the fold binds Positive, the cap and no cover. Both cover mutants redden `a_minted_plane_faces_cover_holds_its_interior` (executed, above). The fold rows I read but did not mutate. I did not re-time
the filleted blocks.

**E6 (T4, T5, T6, T9).**
- `enters_material_at_reach` goes through the door with `ENTERS_MATERIAL_ROWS`. My mutant shows
  its row is pinned.
- **`Levered` holds the shape at `decide_at_reach`**, which takes only `Levered::{first, second}`.
  But `decide_past_a_zero` is `pub` and takes the caller's own `lower: Decided` unchecked (m3).
- **`ReachBounds::exact` is honest at every non-test site I found.** `dihedral::folded_lever`
  (`dihedral.rs:1225`) wraps a length "that is not a wedge's reach". `edge_wedge::zero_end_stop`
  is test-support. Every other site is a test with a fixture lever.
- The mark is decided once: `decide_past_a_zero` is fed the walk's own Zero (`decision.rs:424`).
- One fold: `fold_arms` is gone.
- **My sweep by shape.** I listed every call of `gate_at_reach`, `decide_past_a_zero`,
  `EdgeReach::below()`, `Farther::below()`, `folded_lever`, and every `.below()` in
  non-test topo/sweep/step-import source. Beside the door's list, it finds the public routes in
  m2 and nothing new that decides a Zero.

**E7 (T10).** On a refused `image_with_tips` read (other than `Corrupt`, which panics through
`torn_outer_loop`), `sphere_window` (`cover.rs:785-808`) returns `None`. The face's cover is then
the sphere's whole cover met with the aim cut. That holds the face, so it is a true bound from
above, looser. The refusal raised inside is not surfaced to the reader: it stays in the k_stats
escalation log of the frame that asked for the cover. It is not a fallback that answers in its
place, since the result is only looser, but it is a logged escalation that decides nothing (N3).

**E8 (T12–T17).**
- **Rosters**, past the first panic: head and base give the same violation set, 21 distinct
  lines each, identical (`delta/roster-violations-*.txt`). I count distinct lines; the body's
  "47 = 47" counts another way. T12 holds.
- **T13.** The body now says main read the points alone. The analysis README dates each note and
  retracts `attribution.md` §4. Holds.
- **T14.** All 28 anchors of `mutants.py` occur once on the head. The script runs under the
  caller's environment: unless CI's profile variables are exported it rebuilds at default
  settings, and it sets `CARGO_INCREMENTAL=0`.
- **T15.** The row carries the third and fourth doors and R1's argument. Holds.
- **T16** (by the hosted log for the head): `r2_link` symbolic 833 at its new floor 833, frozen
  668 over main's ceiling 656. Base `f8553c3ebf`, run here: link 805 / numeric 929 / frozen 668;
  bracket 1310/1570/374; pad 1471/1703/59. Head (hosted log): link 833/957/668; bracket
  1324/1584/374; pad 1527/1759/59. The frozen counts are identical on every document, and
  symbolic and numeric each rise by 28/14/56, the Zeros asked again and their `reach_fold_binds`
  readings. **T16 holds.** The link's red is frozen 668 over 656 on both trees, so it is main's.
  The head's link floor is met at equality (833 = 833).
- **T17.** Pins read as stated; not re-counted.

**E9.**
- `face_normal::tests::no_source_file_folds_the_bit_by_hand` is red on head and base identically:
  `crates/sweep/src/blend/battery.rs`, `axis`, 1. The unit does not touch that file. **Main's.**
- geom-brep `recourse_roster::every_decided_name_is_read` is red on both with the same list
  (nine consts and two forwarders, `ends_as` and `past_band`). **Main's**, as the body files it.
- `r2_link`: see T16. Red on both trees on frozen 668 over 656: main's (`main-red-sym11s-link-freezes-669-forms-against-a-ceiling-of-656`). Not a finding against T16.

**E10.** `decide_at_lever`'s doc (`validate.rs:559-567`) now says its rule "holds where both
ends are known", and points a reach whose bound from above may be missing to `decide_at_reach`.
They still differ. `decide_at_reach` also serves a definite sign from one end where both ends
ARE known: a lazy cover that would read fine is never read. So the true distinction is the
reading's shape (`Levered`), not whether the upper end is known. `reach.rs`'s module doc says
that correctly; the other doc's qualifier does not (N1). The body's account of the pair is true
of this head: both doors exist, the docs cross-reference, and nothing is unified.


## Style

Questions exercised:
- **Q1.** `ReachRows.acts` against each caller's `match`; the two doors; `TurnReach` and
  `Nearer` beside `ReachBounds`.
- **Q2.** The `decide_at_lever` qualifier.
- **Q3.** Can the `Acts` rows go red: three cannot (m1).
- **Q4.** The `below()` narrowing against its other routes (m2).
- **Q6.** The fresh-instance trap, twice: m1 and m2.
- **Q7.**

Not exercised this round: Q5 and Q8.

Findings:
- **S1** `reach.rs:266-275`. `Acts` is an enum with one useful non-default arm. The knowledge it
  carries lives in each caller's `match` already; a door that took the caller's map from sign to
  action would hold both in one place. likely.
- **S2** `reach.rs:345`. `gate_at_reach` is the identity on `below()` behind a closure. It names
  the gates, which helps a grep, but it guards nothing (m2). likely.
- **S3** `wedge_reach.rs:414`. `EdgeReach::below()` is `pub` while `ReachBounds::below()` was
  narrowed. Two spellings of one length, and only one is narrowed. sure.
- **S4.** The T11 straddle row is the only behavioural pin of the rule, and it stands on an
  invalid body. My revolve probe reaches the same straddle through `sweep::revolve`, a public door,
  on a body main also refuses. It would pin the rule on a body a user can build. unsure whether
  it is wanted.
- **S5** `mutants.py`. The mutants are text anchors that pass only if each `old` string occurs
  once. A refactor of `reach.rs` fails them loudly, which is good; the build environment is
  implicit (N4). likely.

Ratings, for the unit as it now stands:
- **idiom/structure 3.** `Levered` fixes the door's shape well, and one fold replaces two. Against
  that: per-caller `Acts` constants that nothing checks, three public routes around `below()`,
  `decide_past_a_zero` open to any `lower`, and two both-bounds doors.
- **test quality 3.** 27 of 28 of the author's mutants are killed. The three I re-ran agree, and
  the cover rows go red on both of R1's cover mutants. Against that: three of five false `Acts`
  survive the full suite; the rule's only behavioural row stands on an invalid body; the
  unfinished doors are held by a source check.
- **doc/comment honesty 4.** Every count I re-took matched the body: the 25 new tests, the roster
  sets, sym11's figures on both trees, the two hosted reds being main's, the mutant results.
  Against that: `decide_at_lever`'s qualifier names the wrong distinction (m4), and "taken as
  held" is presented as safe (N2).

What each count is judged against:
- test counts: the other tree's run of the same profile, ε and seed;
- roster lines: the other tree's list, as distinct lines;
- sym11: the other tree's run (base local, head from the hosted log of this head);
- mutant results: the unmutated head's pass on the same filter.

The probe outputs were taken with dev-profile example builds made after every test run, because
a nextest run of `-p sweep` rebuilds the package's examples in its own target directory. One
interim read of the head probe came from a build made under my `Acts` mutant: it showed the
base's behaviour, `LaminaWedge`, as that mutant should. It is not cited.
