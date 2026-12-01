# Second delta read: PR 7543, `oneround/conic-pair-readers`, the merge of main and the last pass, frozen at `5f1605d436`

Third read by the lane that reviewed `6510faceec` and re-read `cc003c1b3c` (`review-report.md`, `delta-report.md`
beside this file). Base for every comparison: main at `812374b83`. Everything this read ran is under
`analysis/oneround/conic-pair-readers/review3/` on `oneround/conic-pair-readers-review`. No helper agent was used.

## Verdict: APPROVE-WITH-FIXES

Nothing is certified wrongly in the box, on the merged tree, by any reading I could take: the unit's ladder and its
join against main reproduce byte for byte, the suspects' harness reads 0 wrong at both ε, and my wall ladder's 1,980
in-box readings per ε read 0 wrong and 0 right-to-wrong. The meet in `nearer_by_belly` is sound: I could not make it
disjoint, and the implementer's corrected argument (one real at an enclosure) is the true one; the doc on the head is
wrong about why. All six MINORs of the last read are disposed of and their rows now die on my mutants. What is left
is four MINORs, none a wrong answer: the belly kept in `Over::of` costs right answers the unit had before the merge
and that the parallel gate's own fix shows how to keep (m1); main's belly-posed roots were dropped in the merge (m2);
the doc on `nearer_by_belly` argues from a false premise (m3); at ε 1e-6 two apart twins main answers are newly
refused and listed untraced (m4).

The differential: head 11,090 of 11,090 at 1e-9 and 11,089 at 1e-12; main 11,071 of 11,071 and 11,070; the one red
at 1e-12 is the same row on both (`sweep::a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta`).

## What was executed, and what was only read

EXECUTED, own worktrees and target directories, on the frozen head and on main `812374b83`:

- The unit's ladder, oracle and `join.py`; my wall ladder (`review2/ladder_wall.rs`); the suspects' harness with its
  oracle and tables (`OnSurface::under` made `pub` for the run): head and main, ε 1e-9 and 1e-12. Each joined to
  main, and the head's readings joined pose by pose to my runs of the previous head `cc003c1b3c`.
- `review3/probe_meet.rs`: the two readings the meet intersects, on 8 sections (`a` 1e2 to 1e9, fat and thin), 294
  planes each, the `Interval` conic built four ways (lifted by `map_scalar`; `Ellipse::anchored` at `Interval` from
  point inputs; from directions an ulp wide; lifted after a re-seam): 9,408 `Interval` pairs, and the `f64` parting.
- `review3/probe_miss.rs` (the plane 30ε off a section's own, both sides, three sizes, both ε);
  `review3/probe_far_roots.rs` (root placement on a far-centred ellipse).
- Two bisecting mutants on the whole suspects' harness at both ε (B1, B2), and thirteen mutants each alone at 1e-9
  and 1e-12 against 578 tests of geom and geom-brep (baseline 578 passed); one of them again against the slow far
  rows.
- The differential (`--profile ci`, geom, geom-brep, topo, sweep, step-import), head and main, both ε.
- The torus fuzz row at the four seeds of S3, on main and on the head; the head's `arc_held_rows.rs` copied onto
  main and run there at ε 1e-6 (it compiles on main unchanged).
- `cargo fmt --all --check`, `scripts/run-gates.sh` (70 gates, exit 0), `scripts/work.py lint`, on a clean checkout.

ONLY READ: the diff of the head against main under `crates/` (24 files, +6794 −489); the plane door, `Over`,
`Range`, `nearer_by_belly`, `belly_along`, `meet_readings`, `RigidMotion::squared` and `map_scalar`; the test edits;
the P2 row; the PR body. NOT DONE, and why: clippy; mesh (`route_rows`, `d9_mesh_goldens`, the budget rows: priced
out, the report itself says some do not finish) so E7's digests and counts are read, not re-taken;
`analytic_edge_limbs` on V4's section (E6's last step); the slow set beyond GERM's far rows and the torus fuzz row;
Python.

Counts are judged against the unit's 60-digit oracle, or against main's run, or against my run of the previous
head, as stated at each.

## Findings

No MAJOR.

### MINOR

**m1. The belly in `Over::of` costs right answers the unit had before the merge, in the box, and the parallel
gate's exception was applied to one of two sibling screens.** DEMONSTRATED (bisected), `sure`.
`15e03ac7e` found that the plane door's parallel gate must read the height's own extremes and not the belly's,
because at `f64` the two are different models a few `u·a` apart (re-taken: mutant B2 puts the gate back on the belly
and the suspects' own+30 goes right to refused, 6 readings at 1e-9 and 24 at 1e-12, exactly as reported; they are
right on main). `conic_conic`'s screen for a pair in one plane is the same gate in `curve_pair`, and it still reads
the belly (`pose.rs:1911-1912`). Mutant B1 gives `Over::of` the height's own extremes:

- On the suspects' harness at 1e-12, `f64`, three readings go from refused to right: family G, two arc-held
  ellipses in one plane, `a` = 1e8, at 0, 0.3 and −3 m. They were right on `cc003c1b3c` (my run of that head:
  1959 right, 585 refused; this head: 1956 and 588; B1: 1959 and 585). Main reads all three wrongly, so against main
  nothing is lost; against the unit's own last head three in-box right answers are.
- In `arc_held_rows`, B1 turns two rows red at 1e-9 and one at 1e-12 with "listed as refusing, but answered": the
  in-plane circle and the two ellipses in one plane at `Interval`, entries of the `IN_PLANE` reason, of which the
  merge added 22. The report says of those 22 that main's tip refuses them alike. True; and the previous head
  answered them, and the head would again without the belly there.

So the answer to "can a decision move on it at 1e-12 in the box": yes, toward a refusal, never (that I found) toward
a wrong answer. The belly cannot simply leave `Over`: GERM's slow far rows need it (m-table, E1b). The sweep the fix
owed was "every screen that reads the nearer extreme where the swing is in the band", and it took one.

**m2. Main's roots were posed from the belly; the merge reads them from the height's cancelling extremes.**
DEMONSTRATED (measured value), `sure` of the measurement, `unsure` whether any verdict moves.
On main, `Range::first_harmonic` took its extremes from the belly and `harmonic_roots` read the half-chord from
them (`cross = belly/2A`): "to its own relative precision" was true there. On the head `Range::along` keeps the
belly for the extremes' signs and hands the roots to `Height::roots`, which for a centre-held conic forms
`c₀ ∓ A` and loses the belly's digits (`conic.rs`, `centred_roots`). On a far-centred ellipse crossing a plane
shallowly at its vertex (`review3/probe_far_roots.rs`), the half-chord by `Height::roots` stands off the belly's by
3.8e-9 m at a size of 1e3, 5.1e-7 m at 1e4, 1.5e-5 m at 1e5 and 5.4e-4 m at 1e6 (depth 1e-9), and by 4.2e-5 m at
1e6 with the crossing 1e-8 deep. In `curve_pair` these are seeds a polish refines, and GERM's rows (signs, and "wrong
nowhere") pass, so I found no answer that moves; but this is the one piece of main's week in these readers that the
merge did not carry, and the report's list of what was kept does not say so. (The plane door's own roots cancel the
same way on main, `r − |d₀|` plain, so that door is no worse than main.)

**m3. The doc on `nearer_by_belly` gives a false reason for a true thing.** BY-INSPECTION, with the probe, `sure`.
It says the two readings "part by the stored seam's departure from square (about `u·a`)" and that the meet holds
because the belly's enclosure is "wide by the conic's size … that width … holds the `u·a` by which the two readings
part". That is not why. At an enclosure both spellings are evaluated over one box of frames, and every box a mint
produces holds an orthonormal frame (`squared_as_stated` and `map_scalar` enclose the polar factor;
`squared_about` squares at the scalar; the exact mints are orthonormal points), where the two formulas are one real;
so the two ranges share that value whatever their widths. The probe finds 0 disjoint pairs of 9,408, with widths of
about 30 `u·a` (belly) and 70 `u·a` (height). At a point scalar the parting is real (measured: 1.1e-14 m at
`a` = 1e2, 1.1e-13 at 1e3, 1.2e-10 at 1e6, 1.8e-7 at 1e9) and nothing is intersected. The doc as it stands would
license a meet of two readings known to be `u·a` apart on the strength of a width, which is the misuse
`meet_readings`' own doc forbids. The implementer's proposed correction is right and should land. Two things it
should also say: the argument needs the box to hold a rotation (true of every mint I read; no type states it), and
`Over::of` passes the belly a plane point `o + n·level`, which is the same real only for a unit `n`.

**m4. At ε 1e-6 the head newly refuses two apart twins that main answers rightly, in the box, and the list calls
them "not traced".** DEMONSTRATED on main by the unit's own rows, `likely` (read off the row's two reports, not
off the answers themselves). The head's `arc_held_rows.rs` on main at 1e-6: the small-ellipse row reports the
`Interval` twins at `a` = 1e9, thin, 0.3 m and 5 m (listed `UNREAD`, row `Tangency`) as "listed as refusing, but
answered", and does not report them among its failures, which is where a wrong answer or an unlisted refusal would
be; so main reads both apart, rightly. (The third pose it reports the same way, the meeting at 0.3 m, main refuses
on another row.) These are poses within metres of the anchor, the seam at the anchor: inside the acceptance as
re-cut. The acceptance tables were taken at 1e-9 and 1e-12 and do not see them; the sentence "the only in-box
right-to-refused are the wall's 22, F's 13 and 51, and G's 1" is true at those two ε and two short at 1e-6. A
refusal of an apart pose, never a wrong answer; it wants either a trace and a line in the P2 row or the number
corrected.

### NOTE

**N1. The door answers `Miss` while holding an exact reading that the stored curve crosses.** DEMONSTRATED
(`review3/out/miss.txt`). The plane 30ε above an arc-held section's own plane: at ε 1e-12, `a` = 1e9, the belly is
+3.0e-11 (3 Kε: by the stored numbers the conic crosses that plane, far round), at `a` = 1e6 +8.6e-12, and at
ε 1e-9, `a` = 1e9, +8.6e-9; the door answers `ConicPlaneMeet::Miss`, documented "the carrier definitely never meets
the plane". Main answers the same, so nothing regressed, the span beside the anchor does miss, and the crossing is
megametres past the box: it belongs on the design row, which does not have it. The new comment at the gate states
the fact and chooses the span.

**N2. The graze side's refusal is now unreachable.** `decide_nonzero("curve_face_pose_graze_side", …)` reads the far
extreme, at least `R` past the plane after the parallel gate passed `R`; its `map_err` arm and the row name stay.
The rewritten topo row (`a_graze_side_is_read_on_its_far_extreme…`) is right against the geometry: a circle of
radius 2ε with its centre ε off crosses the plane by ε, a touch, where the old row pinned a refusal.

**N3. E4's premise.** Main does not answer the `MAP_RESIDUAL` pose: it escalates `pcurve_map_residual`
(`ResultNotAtRest`). The head refuses at the end pin, as the other `AXIAL` poses. A refusal at one rung became a
refusal at another, as on the first head; no class of valid bodies newly refuses on this evidence. I read it and
did not run it at 1e-12 alone (the differential's sweep run covers the row: green).

**N4. `arc_held_rows` is 3,459 lines, 2,650 of them a hand-kept census of 204 refusing poses.** It does what m1 of
the last read asked (Q1 below: 97 rows red), and "a listed pose that answers is red" keeps it honest. It will also
turn red on every improvement, and 204 of roughly 670 readings are excused: 30 per cent of what the rows read is a
refusal.

**N5. `f64` refusals of MEETING poses in the box are on that list as `UNREAD`** ("not traced"): two arc-held
ellipses in one plane at 1e-9 (`a` = 1e9) and 1e-12 (`a` = 1e6, 1e9), on `curve_pair_pose_basin` and
`curve_pair_pose_swing`. They are refusals main reads wrongly; they are also the poses m1 touches.

## The claims

**E1.** (a) No disjoint meet found (9,408 pairs, four builds); none of the builds hands the readers a point-thin
seam column; the one-real argument holds for any box holding a rotation, and I found no mint at `Interval` that
produces non-orthonormal point columns (read: `squared`, `squared_as_stated`, `squared_about`, `map_scalar`, the
exact axis mints; `likely`, not exhaustive). Other scalars take the default `meet_readings`, the belly alone, as
`f64` does. Mutant E1a (the meet dropped, the belly alone at `Interval`) is killed by the arc-held graze row, so the
meet is load-bearing there; E1b (the belly dropped) survives the 578 ci rows and is killed by three of GERM's slow
far rows; E1c (the selection swapped) is killed by 27. (b) m1. In the box at `a` ≤ 1e3 the parting is at most
1.1e-13 m, a tenth of ε at 1e-12, and the wall ladder shows no reading moved by the merge at any size
(0 of 2,736 per ε against the previous head).

**E2.** Re-taken exactly (B2: 6 and 24, all right on main and on the head). The other direction: on the suspects'
harness nothing right on main is refused or wrong on the head at that gate (the only right-on-main losses are the
pre-merge groups). The argument at the gate is true (`R` in the band, so `at ± swing` cancels nothing); N1 is what
it costs.

**E3.** Tests main gained that week and the merge edited: `pose/far_rows.rs` (re-plumbed onto `Height` and
`nearer_by_belly`; assertions the same; the screen row now reads `extremes_as` on the helper's ends, equivalent to
main's `clear_all_round`); `far_graze_rows.rs` (extended to the arc-held placement, stronger);
`sweep/tests/section_end_poses.rs` (`MAP_RESIDUAL` removed: N3); `topo/src/splitting/classify.rs` (the graze row
rewritten: N2, the reason holds); `topo/src/torus_region.rs` (`KEPT_TORUS` 35 → 25: an equality pin on last bits,
read, not re-derived, as before); `mesh/tests/route_rows.rs` and `d9_mesh_goldens.rs` (digests re-pinned: not run).
Lost: m2. The belly's logic has one home, `nearer_by_belly`, with four callers; no second copy. `belly_across` is
kept with no caller. `extremes_as` (`curve_pair/pose.rs`) and `extremes_residual_as` (`curve_face/pose.rs`) remain
two spellings of one three-arm match, as noted twice before.

**E4.** N3.

**E5.** Reproduced. Unit ladder against main, in the box, seam at the anchor, 432 per lane per ε: head wrong 0,
right→wrong 0, right→refused 0 (main wrong 30, 36, 107, 72); `join.txt` equals the committed
`ladder/join-base-head.txt` byte for byte. Wall ladder, 990 per lane per ε in the box: head wrong 0, right→wrong 0;
right→refused 22 (`Interval`, 1e-12), 0 elsewhere (main wrong 52, 72, 220, 139). Suspects: head 0 wrong at both ε
(main 169 + 6 and 566 + 24), right→refused against main F 13 and 51, G 1; the four tables equal the committed ones.
No apart twin reads a meeting. Against my runs of `cc003c1b3c`: the ladder and the wall ladder moved **no** reading,
in the box or past it; the suspects moved the three of m1. So "the merge moved no in-box reading to wrong or
refused" is true against main and three short of true against the unit's own previous head.

**E6.** The data steps hold: exactly one in-box reading at `a` ≤ 1e3 on the wall ladder moves right to refused at
1e-12 (circle door, `Interval`, `a` = 1e3, θ = 1.0, γ = 90°, the 20ε twin, `curve_pair_pose_basin`); main's
`Interval` lane reads that pose apart at 0 too, where the truth is a meeting (gap 1.1e-15), so main is wrong there;
the head refuses both; `f64` is right on both trees at 0, 20ε and 1000ε. The `analytic_edge_limbs` step I did not
run.

**E7.** The digests, `KEPT_TORUS` and the counts are read only. The question I ran: **yes, the two `UNREAD`
small-ellipse entries at 1e-6 are right answers on main that the head newly refuses** (m4).

**E8.** m1 of the last read: Q1 (every `line_conic` and `conic_conic` pose refuses) now turns 97 rows red at both ε.
m2: `level_on` reads both centres through the gated `Conic::center` with its `#[expect]`, charged, and N5 (the `x₀`
term zeroed) dies on the new `the_level_fourth_bound_holds_with_the_centres_far_apart`. m3: the graze side is the
far extreme's sign; G1 (the nearer extreme instead) dies on 10 rows. m4: the P2 row now says what its statement was
measured on. m5: the far thin pose is in the slow set, not ignored (read). m6: N7 and N8 die on the two new
`held_bound_rows`. S1, S2, S3 survive, with arguments that hold as they did. The torus seeds: all four are red on main and on the head alike, at the same
line (`circle_roots.rs:301`), two at 1e-9 and two at 1e-12 (`review3/out/seeds.txt`); main's class, as claimed.

**E9.** `nearer_by_belly`'s doc: false in its reason (m3). The parallel gate's: true (E2, N1).

## Mutants (each alone, 1e-9 and 1e-12, 578 tests; baseline 578 passed)

| mutant | result |
|---|---|
| Q1 every `line_conic` and `conic_conic` pose refuses | killed, 97 rows |
| N5 `level_on`'s `x₀` zeroed | killed, 1 (`the_level_fourth_bound_holds_with_the_centres_far_apart`) |
| N7 `one_curve_gap` uncharged | killed, 1 (`the_one_curve_gap_holds_a_derived_centres_rounding`) |
| N8 `Slant::read`'s turn swapped | killed, 1 at 1e-9, 2 at 1e-12 |
| G1 the graze side on the nearer extreme | killed, 10 |
| E1a the meet dropped, the belly alone | killed, 1 (`the_plane_door_reads_a_plane_grazing_an_arc_held_ellipse`) |
| E1b the belly dropped, the height's own reach | **survives the 578**; killed by 3 of GERM's 4 slow far rows |
| E1c the nearer selection swapped | killed, 27 |
| B1 `Over::of` on the height's own extremes | red only as "listed as refusing, but answered" (m1) |
| B2 the parallel gate through the belly | killed, 1 (`the_plane_door_reads_an_arc_held_ellipses_own_plane`) |
| S1, S2, S3 | survive, as claimed |

## Style

Questions exercised: Q1 (second copies: E3), Q2 (the two long docs: m3, E9), Q3 (mutants), Q4 (who cited main's
readers: `far_rows`), Q5, Q7. Q8 not repeated.

- **A fix applied to one sibling** (m1): the class is "a screen that reads the nearer extreme with the swing in the
  band", and `curve_pair` has one. `sure`.
- **A justification that postdates and misdescribes its code** (m3): the meet was written first and the width
  argument fitted to it. `sure`.
- **A census by hand** (N4): 204 tuples of eight fields. It is honest and it is enormous; a list that is a third of
  the readings is a result, not a fixture. `likely` it wants to be generated or to be the ladder row.
- **Dead arms kept by a merge**: `Conic::belly_across` (no caller), the graze side's refusal arm (N2). `sure`.
- **Two models in one decision at `f64`** (the belly's stored seam, the height's stated plane) is now a property of
  three readers, stated in one doc comment and one gate comment. It deserves the onecopy seam row's attention more
  than this unit's. `likely`.

## Ratings, for the unit as it now stands

- **Idiom and structure: 4.** One helper for the belly, one home for the roots rule, the centres gone or gated;
  held back by the half-swept gate and by roots that left main's posing.
- **Test quality: 4.** Every mutant of mine that survived the last read now dies, a refusal can turn the rows red,
  and the in-box ladder slice is a row; held back by the size and excuse-rate of the refusing census.
- **Doc and comment honesty: 3.** The body and rows are scrupulous about scope; the one new piece of reasoning the
  merge added, on `nearer_by_belly`, is wrong, and the report's "kept main's belly" omits the roots.
