# Review of PR 8333 (`oneround/link-departure`), unit `the-links-cone-takes-the-departure-record`

Frozen head reviewed: `09db691351eb791279cf3220686aff56dbcd37eb` (`git rev-parse HEAD` agreed; nothing later read).
Isolation: no other review, report, branch or PR comment was read or glimpsed. Nothing under `analysis/` was read.

## VERDICT: NOT-MERGEABLE-AS-IS

Four MAJORs, all demonstrated. Two are classes of valid bodies that were decided on the base and refuse on the head (Ev's condition; the PR body says there is none). One is a slow-set source walk this diff turns red, which the hosted run did not run. One is that the unit's acceptance ("no site of the census tangent link reads one bound"; each decision at the lesser arm) is not pinned: 8 of 12 mutants of exactly those properties survive the whole topo `ci` set.

What is good, briefly, because it bears on the fix pass: the generic readers are right where I could test them. One cone stated in both pictures (unit rays at an exact arm of 1) reads alike on 15,426 of 16,000 probes with 0 disagreements and 574 unread by both. The Boolean's gathered cone does not move against true main. Of the 93 battery verdicts that move, 77 move toward a decision, and the ones I checked by hand are right.

## A correction to the dispatch first

**The stated base `5f13b8434` is not main; it already holds two of the lane's own commits.** `5f13b8434` is the lane's merge of main (`2417cd6b9a`) into its branch, whose first parent `07d3d5b713` is "Sector and Cone generic over the ray's picture", after `83d448ca17` ("the one both-bounds agreement takes a caller's rule; … `Dir`"). `git diff --stat 2417cd6b9a 5f13b8434` is 551 lines added over `geom-brep/src/extent.rs`, `topo/src/link.rs`, `link/picture.rs` and rows. So every "base against head" figure in the PR body (36,283 gathered-cone readings, 0 moved, and so on) compares the head with a base in which `settle_at_bounds` and the generic `Sector`/`Cone` already exist. The PR body words it "base `5f13b8434` (main at or past `2417cd6b9a`)", which reads as main. My comparisons below use `2417cd6b9a` (the merge base with `origin/main`). Confidence: sure. See MINOR 6.

## Findings

### MAJOR

**M1. A face with no boundary edge refuses every touch held inside it: a whole sphere touched by its own solid newly refuses.** `crates/topo/src/census.rs` `tangent_sectors` (the `reach` closure, about line 10061) with `crates/topo/src/cover.rs` `face_reach_below` / `reach_below`. The arm of a tangent whole plane needs a bound from below, read as the farthest of the boundary's *edges*; with the lone vertex passed over, a face whose boundary is only a lone-vertex loop has no edge, `reach_below` answers `NoEdge`, and the census maps it to `Curved(Unreadable)`. The base sized the same fan from the face's cover and decided it. Deviation (b) fixed the face that holds a lone vertex *beside* edges and left the face that holds *only* one. Confidence: sure. **DEMONSTRATED** (`probes/ball.rs`, a ball built as `mvfs` + a sphere carrier, a parallelepiped's corner of the same solid resting on it at an interior point of the sphere face):

```
cargo nextest run -p topo -E 'test(rv_a_corner_resting_inside_a_whole_sphere_face)'   (logger on)
              base 2417cd6b9a          head 09db69135
off           Rest                     Unread(Curved(Unreadable))
into          Crossing                 Unread(Curved(Unreadable))
straddling    Crossing                 Unread(Curved(Unreadable))
```

The same would hold for any edge-free face held `Inside` (a full torus); I built only the sphere. I did not check whether the revolve's ball (`sweep::test_support::ball_about_origin`) has an edge on its sphere face, so how much modelled geometry this reaches is unsure; the class itself is sure.

**M2. Corners a few escalations off a neighbouring face, decided `Rest` on the base, refuse `InBand` on the head.** `crates/topo/src/link.rs` (`Dir::drawn`, `Dir::turn`, `corner_fan`) and `link/picture.rs` (`Dir`'s `cut`, `mid`, `between`). A battery of 3,800 own bodies (`probes/battery.rs`: the suite's own post, thorn and spline-crease fixtures with a deterministic generator of corner edges: lengths 1e-3 to 1e2, directions random or along the seat's frame lifted by 0.5 to 3 of the band's zero or 3 of its escalation; near the origin and a kilometre off) read on both trees:

```
3800 bodies, 93 verdicts differ (probes/battery-moves.txt):
  45 Unread(InBand) -> Crossing        10 Rest -> Unread(InBand)
  30 Unread(InBand) -> Rest             2 Rest -> Unread(Curved(Unreadable))
   2 Unread(InBand) -> Unread(Curved(Unreadable))
   2 Unread(Curved(Unreadable)) -> Crossing
   2 Crossing -> Unread(InBand)
```

Fourteen readings (seven distinct bodies, each at both placements) were decided on the base and refuse on the head: `Arc#412`, `Corner#135`, `Corner#288`, `Corner#359`, `Thorn#141`, `Wall#386` (Rest lost) and `Arc#157` (Crossing lost). Every one has an edge lifted exactly three escalations (`3e-8`) or `1e-6` off a plane or a ray of the seat, beside an edge 10 to 1e5 times shorter or longer. A second probe (`probes/class.rs`, `Corner#135` with the lift and the short edge varied) shows the dependence:

```
lift    short x1         short x3   short x10        base (all nine)
3e-8    InBand           InBand     InBand           Rest
1e-7    InBand           Rest       Rest             Rest
3e-7    Rest             Rest       Rest             Rest
```

The cause as I read it (likely, not traced decision by decision): a direction drawn between two bounds takes the lesser of their arms, so a face spanned by a 0.3 edge and a 0.04 edge is read against its neighbours at 0.04 in every direction, including along the long edge, where the face itself reaches 0.3 and stands three escalations off. The row at `3e-8` with the short edge at ten times its length still refusing says a second lesser arm is in play that I did not identify. The PR body's "No class of valid bodies newly refuses" is false on the base it should be measured against, and the condition Ev set (PR 7140) applies. Confidence: sure of the measurement, likely of the cause. **DEMONSTRATED** (commands above; both logs' joins are in `probes/`).

**M3. The diff turns a slow-set source walk red, and the hosted run did not run it.** `crates/geom-brep/src/extent.rs` `settle_at_bounds`; the row is `geom-brep::all recourse_roster::every_decided_name_is_read`. Confidence: sure. **DEMONSTRATED**:

```
cargo nextest run --profile ci --ignore-default-filter -p geom-brep -E 'test(=recourse_roster::every_decided_name_is_read)'
head 09db69135:  FAIL  crates/geom-brep/tests/recourse_roster.rs:310
  a forwarder no carrier declares: `settle_at_bounds` hands its parameter `straddle_name` to a decide
  site, so its callers' names are read nowhere — declare it a `NameCarrier::Call`: extent.rs: settle_at_bounds: straddle_name
base 2417cd6b9a: PASS
```

What it means beyond the red row: the six new K rows the link straddles under (`link_plane_straddle`, `link_wedge_straddle`, `link_ahead_straddle`, `link_arc_straddle`, `link_second_order_straddle`, `link_nappe_straddle`) are names the roster does not read. The hosted run's slow set took 23 of 2,970 entries, none a source walk (`slow_set.py` selects by the file a test is *spelled in*, not the files it walks).

**M4. The unit's acceptance is not pinned: 8 of 12 mutants of "both bounds" and "the lesser arm" survive the whole topo `ci` set.** `crates/topo/src/link.rs` (`dir_rows`, `arm_rows`), `crates/topo/src/census.rs` (`departure_feed_rows`, `lone_vertex_rows`). Each mutant was planted alone on the frozen head and run against `cargo nextest run -p topo --profile ci` (4,726 tests; `probes/mut.py`, results in `probes/mut.log`). Confidence: sure. **DEMONSTRATED**:

| mutant | result |
|---|---|
| A `Dir::turn` at its first operand's arm (`self.arm`) | red: `dir_rows::a_turn_is_levered_at_the_lesser_of_its_two_arms` only. `arm_rows::each_decision_…` stays green |
| B `Dir::drawn` at its **second** parent's arm (`b.arm`) | **survives** (the PR's mutant was `a.arm`; both rows draw with the long bound first) |
| C `settle_at_bounds` reads the bound from below alone | red: 13 rows, one of them the link's |
| D `Dir::of_departure` fed `Exact(reach.below())` (the bound from above dropped) | **survives**, `departure_feed_rows` included |
| E a tangent half or whole plane's arm `Exact(above)` (`face_reach_below` unused) | **survives**, `lone_vertex_rows::an_edge_fan_reaches_the_faces_far_side` included |
| F `Dir`'s `side_along` at `x`'s arm alone | **survives** |
| G `second_order::cusp` at `d0`'s arm alone | **survives** |
| H `second_order::kind` at its first end's arm alone | **survives** |
| I `Dir::ahead` at its first operand's arm | **survives** |
| J `Dir::side` at its bound from above alone | red: `dir_rows::a_directions_side_is_agreed_…` |
| K `second_order::thorns` at its first horn's arm (no fold) | **survives** |
| L `rest::whole_nappes` at its first lobe's arm (no fold) | red: 4 apex rows |

So the census feed can read one bound at a departure (D) and at a face's reach (E) and nothing goes red; `face_reach_below`, the function deviation (b) is about, has no row at all; `arm_rows`' name ("each decision is levered at the lesser of its two arms") covers one decision kind (a turn, one way round) and one drawn order. The spec's "each red on the base or under a named mutant" holds for the mutants the lane chose and not for their neighbours. This is a test-coverage finding and I rate it MAJOR only because these two properties are the unit's whole acceptance.

### MINOR

**5. A probe's side of a sector's plane is levered at the probe's own arm, never the lesser of two.** `crates/topo/src/link.rs` `Dir::side`, `Cone::settle_side`; `link/picture.rs` `Dir`'s `side`, `off_reach`. A sector's plane is a bare `Vec3`, so the reading has one arm by type. Probe `p1` (`probes/probe.rs`): a sector whose two rays have arm 1, a direction inside it tilted `1e-11` off its plane: at arm 1e3 the side reads `Positive` and the cone's material `Out`; the same direction at arm 1 reads `Zero`; its *place* in the sector is read at the lesser arm (`Inside`) in both. The row's own reader table says "`Dir::side`, the probe's arm", so this is as planned, and it is what the base did (a point at its own length); but claim L2 and the ruling ("the arm the lesser of the arms of the two things the decision compares, from the operands' types") do not hold for it, and the PR body's "side/turn/ahead are … at the lesser of the two operands' arms" misdescribes `side`. Confidence: sure.

**6. The differential's base is not main** (the correction above). `PR body`, "Verdicts that moved". Against true main I measured the topo `ci` set at the default ε with a logger at `census::self_touch_verdict` and `Cone::reads_tied` (`probes/instr.py`): 200 census self-touch verdicts identical; 17,826 gathered-cone readings on the base, of which 17,224 are identical line for line and the other 602 (620 on the head) all come from `link::cone_fuzz::a_given_side_never_contradicts_the_exact_oracle`, which draws a per-run seed. So the claim survives where I re-ran it; it was not established by the lane's instrument. Not re-run by me: ε 1e-12 and 1e-6, and sweep, verbs, pncad. Confidence: sure.

**7. The door's main entry for a cone of directions takes bare vectors.** `crates/topo/src/link.rs` `metric::Distance::departure(Departure::Rise(Vec3), n: Vec3, arm)`. The four new constructors take `UnitVec3`, as claimed; but `Dir::side`, `turn`, `ahead`, `side_along`, `rest::rise_sign` and `second_order::toward` all decide through the *old* constructor, whose direction and normal are free `Vec3`s. `rise_sign` and `toward` are handed computed vectors (`axis·cos + w·sin·k`, a normalized middle) that are units by trigonometry, not by type. And `second_order::unit` is `UnitVec3::squared`, which is `normalize()`: it makes a unit of whatever it is given, so at the four callers it proves nothing about the input and would silently hide a lever-scaled vector. Each caller I read does hold a unit or a to-be-normalized cross product (`cusp`'s `m × t₀` is only a unit where `m ⟂ t₀`, so the normalization there is doing work). L3 as worded is falsified; nothing wrong was found passing through. Confidence: sure.

**8. "The one implementation of both and agree: every both-bounds reading comes through it" is not true in its own file.** `crates/geom-brep/src/extent.rs` `settle_at_bounds` doc. `agreed` has three callers: `settle_at_bounds`, `read_off` (the gap's `m − g` against `m + g`), and `decide_at_levers`, which agrees two levers' bounds (below with below, above with above) by calling `agreed` directly. No third agreement was written by hand in the link (the only one-bound reads there are `off_reach`, `zero_over` and three refusal payloads). Confidence: sure.

**9. `rest::on_carrier` no longer answers for a curved bound, undisclosed.** `crates/topo/src/link.rs` `rest::on_carrier`. The base read the bound's point at its lever along its tangent against the cylinder, which is on the cylinder whenever the tangent is the ruling's direction, whatever the edge; the head returns `false` unless the bound is a line edge (`r.far()`). The head is the stricter and arguably the right reading (a curve tangent to a ruling is not the ruling), but it is a verdict path that changed with no line in the PR body: **SILENT**. I did not build the body (a curved edge leaving the point along a cylinder face's ruling); none of my 93 battery moves is attributed to it. Confidence: unsure whether any body moves.

**10. Three things are deferred with no file.** (i) `Sector::outward` and the sheet's fields as `UnitVec3`: the ruling of 13:51Z says "a row the lane files"; the PR body says "it is not done here"; no file under `work/` holds it. (ii) The ruling's two-cubes body: the PR body calls it "the second unit's row", and `work/oneround/the-booleans-cones-take-the-direction-picture.md` does not name it. (iii) The same ruling asked for "the apex rows' verdicts measured both ways and one row where the two differ" for the centre's depth; the PR body reports only that no suite verdict moves, and no row holds a body where `l` and `l·cos α` differ. Confidence: sure.

**11. Parts of the acceptance's measurement are absent from the PR body.** The row asks for "decision counts by reader, under both lever functions … each's new refusals and new Zeros reported". The body gives verdict counts and "0 verdicts differ"; no count by reader, no refusals or Zeros per lever function. Confidence: likely (I read the body, not the lane's scratch).

**12. No oracle fuzz reads the direction picture.** `crates/topo/src/link/cone_fuzz.rs`, `cone_oracle.rs` (unchanged in the diff; the row priced "about 6k lines of rows and fuzz … re-fed"). Every exact-oracle fuzzer still builds `Cone<T, Point3>`. My two-picture differential (`probes/fuzz.rs`, liftable as a row) fills part of the gap and found nothing. Confidence: sure.

### NOTE

**13. The strain on L4, answered: the slack rule calls Zero what the approved sentence does not prove.** `crates/topo/src/link.rs` `metric::settle_reported`. The sentence: `AllZero` is "proved by a bound from above over the cover, decided Zero". The slack rule returns Zero as the band reads the distance `d` and never adds the slack to it. Worked reading (probe `p4`, band zero 1e-9, escalation 1.5e-9, tie 1e-9 so slack 2e-9): `d = 5e-10` reads **Zero**, though a point within the slack stands up to 2.5e-9 off, past the escalation; `d = 2.4e-9` refuses; `d = 4e-9` reads Positive. Under the gap rule the first reading straddles and refuses. So over a tie the link's Zero is a `SomeZero` (the read point's), acted on as if it were `AllZero`. It is the base's behaviour, now read at both bounds; with a tie of zero (every suite census link I logged) the two rules coincide. The row appended to `two-both-bounds-doors-…` names the pair correctly. Confidence: sure of the reading; it is pre-existing and the unit did not make it worse.

**14. L8(a), the centre's depth.** `rest::WholeNappe::centre`. The sign of `(axis·n)·arm` does not depend on the arm, so "never a flipped definite sign" holds. The claim's "only in-band to definite" is incomplete: a reading that was a decided Zero at `l·cos α` can also become definite at `l`. And `l` is longer than the nappe's own depth along its axis, where `[lever]` says a definite sign reads the extent from below; the orchestrator ruled it as a drawn direction's arm, and I could not build a body where it decides wrongly (the rulings themselves are read through `circle_off`, which is right at `l`). Confidence: unsure.

**15. `Dir`'s `off_reach` measures the slack at the probe's own arm; `zero_over`, its sibling for the same widened stretch, at the lesser of the arc's two.** `link/picture.rs`. Both read the bound from below, which is the widening direction and sound for what they decide (a miss over the widest stretch holds over every narrower one). But where the arc's other end has the shorter arm, `off_reach` widens less than `zero_over` would. Only reachable with a nonzero tie. Confidence: unsure whether it matters.

**16. A cone of directions "confirms" a crossing by reading it twice.** `rest::sectors_material` (`near = R::near(..).unwrap_or(q)`), `crosses_in_ball`. On the point picture a Crossing is taken only where it reads again drawn into the ball; on `Dir`, `near(q)` is `q`, so `confirmed` equals `through` and the second `winds` is the first. The comment says so honestly. It is why 45 battery verdicts move `InBand → Crossing`; the two I worked by hand (`Wall#168`, `Arc#446`) are real crossings. Confidence: likely sound; flagged because a Crossing invalidates a body.

**17. Five slow-set source walks are red on main itself**, unrelated to this diff: `pcurves::lift_agreement_rows::no_file_outside_the_mint_pins_a_chart_branch`, `boolean::refusal_routes::offer_rows::every_offered_tolerance_passes_just_below_it`, `live::tests::production_reads_an_edges_curve_only_through_the_view`, `euler::tests::a_fan_mev_rebases_…`, `face_normal::tests::no_source_file_folds_the_bit_by_hand` (red on `2417cd6b9a` and on the head alike, run locally). Confidence: sure of the reds; I did not look for causes or check whether my environment contributes.

**18. The worked counterexample (L2).** Probe `p2`: rays with `u·n = 0.3` and `−0.2`, arms between 1 and 3. The direction picture's middle is the unit sum, offset `+0.073` at any arm, side Positive at both bounds; the meet is the direction a fraction 0.6 along the chord, offset 0, side Zero. Both are right as statements about directions in the wedge: the picture never claims where the midpoint of two real points lies, which is the quantity the old design could not bound. Opposite directions' middle is NaN and refuses everywhere (`p3`). Confidence: sure.

## Per claim

- **L1** stands (executed in part, read otherwise). No `Dir` reader forms `p + u·l`; `Dir::far` is read by `rest::on_carrier` alone; the two-picture differential found no divergence. Caveat: `Link::of_tangent` is generic over the picture, so a `Link<T, Point3>` with horns or lobes type-checks and `rest::one_material` would not read them (Style 4).
- **L2** falsified in its letter: `Dir::side` and `off_reach` read one operand's arm (MINOR 5, NOTE 15). The counterexample is decided correctly (NOTE 18). `off_reach`/`zero_over` from below alone: sound (read).
- **L3** falsified as worded: the unit readings mostly enter through `Departure::Rise(Vec3)` (MINOR 7).
- **L4** the agreement stands as one function with two callers; its doc overclaims (MINOR 8); the strain is answered in NOTE 13: the slack rule's Zero is not the sentence's.
- **L5** stands (executed) against true main on topo's `ci` set at the default ε; not executed at other ε or crates; the lane's own instrument used the wrong base (MINOR 6). Point-picture arithmetic read side by side with the base: no reorder found.
- **L6** the suite claim stands where re-run (200 of 200); the rows claim is falsified (M4). The re-baselined apex row is right: two rulings on one ray are one unit direction, their distance apart exactly zero, a decided Zero and so `NoTangentPlane`; a refusal either way.
- **L7** falsified twice (M1, M2).
- **L8** (a) stands read only, with NOTE 14, and owes the row the ruling asked for: a shortcut with no file. (b) the fold stays a bound from below (skipping a member of a maximum only lowers it), so the stated claim stands; the fix is incomplete (M1). (c) a shortcut with no file (MINOR 10). (d) stands: `judge` and `by_round` take `Link<T>`, which is `Link<T, Point3>`; an improvement.
- **L9** I found no reading that shows a sentence unsound. I found the build choosing where the text leaves a choice: "a direction drawn between them … reads the extent it is used over: that same part, **or the face the direction lies in**". The build always takes the first, and M2 is what that costs on a face much longer one way than the other. Whether the second reading is owed there is a design question, not a defect in the sentences.
- **L10** partly falsified: see Style 1, 4, 5, 14.
- **L11** stands (read only; I did not run `run-gates.sh`). The diff touches nothing under `geom-core`, so no door is added to `running`. `ExtentBall::point` in `picture.rs` is 3 in the tree. `settle_at_bounds` is not a lever door (it mints no lever), but it is a public combinator that agrees any closure's two decisions under any name, and the roster walk already says so (M3). `face_reach_below` is a fold over existing reads, not a door.
- **L12** the second unit's acceptance covers `Cone::gathered`, `Fan::rays`, `BoundSupport::Conic` and the tie's two acts by name; the censusread row and the appended note are accurate. Two deferrals have no file (MINOR 10).
- **L13** below.

## Spec deviations

Reported in the PR body: the `parting_at` squaring; the centre at `l`; the lone vertex passed over; the point link's `1.01` (filed); the two-cubes body (deferred, unfiled); the deleted row.

**SILENT:** the measurement's base (MINOR 6); `on_carrier` refusing curved bounds (MINOR 9); `Dir::side` at one arm against the acceptance's "each reader's lever is named in its doc as the lesser of its operands' arms" (MINOR 5); the absent decision counts (MINOR 11); cone fuzz not re-fed (MINOR 12); the unfiled `UnitVec3` row and the absent centre-depth row (MINOR 10).

## L13: the run, and what I ran

Hosted run 47544982429, `test (kernel)`, read from the job log by a helper and checked by me against the summary lines: it tested the merge `d354dfc` of the head into `6fd634b`, scope `geom-brep step-export step-import stl sweep topo test-utils`. Default ε: 10,833 passed, 2,809 skipped (2,027 by the `ci` default filter). ε 1e-6 and 1e-12 over geom-brep and topo: 7,191 passed each (one slow at 1e-12). Slow set: 23 of 2,970 selected, all passed, none a source walk. Doc-tests ran (`cargo test --doc`): geom_brep, sweep and topo with passes, 0 failed. Skipped by the change filter as jobs: python suite, tools, step fixtures, demos, sym instrument, interval, viewer. fmt, clippy, gates and rustdoc are the lint job's (green; its log not read).

Run locally on the clean frozen head:
- the 21 slow-set tests of topo and geom-brep that read source (the helper's list; a walk reached two helpers deep could be missing): 15 pass, 6 fail. One failure is this PR's (M3); five are red on main too (NOTE 17).
- `(cd demos/tour && cargo clippy --all-targets -- -D warnings)`: clean, exit 0. The same in `demos/wild`: clean, exit 0.

## Style

Questions exercised: Q1 (the prose grep and a constants grep over `link.rs`, `link/picture.rs`, `link/second_order.rs`), Q2 (the reconciling-comment grep; read by hand in the diff), Q3 (the twelve mutants), Q4 (partly: `on_carrier`'s premise, stale ray docs), Q5, Q6, Q7, Q8 (`picture.rs` and `second_order.rs` end to end; `link.rs` as its 2,165-line diff plus the functions I chased, **not** end to end).

1. `link.rs` `fan` (about 3663) and `turned` (about 3404): the eight-turn table, the `FRAC_1_SQRT_2`, the `take(len/2 + 1)` and the closing wedge are written twice, once over points and once over directions. A unit whose claim is "one reader set, nothing kept in step by hand" mints a second copy of the fan. The prose grep finds nothing; the constants grep does. sure.
2. Straddle names: `LINK_PLANE_STRADDLE` is declared in both `picture.rs:253` and `second_order.rs:35`; `"link_nappe_straddle"` is a bare literal four times in `link.rs` (5156, 5205, 5224, 5415) under two different first names (`LINK_PLANE`, `LINK_TIE`); `dir_rows` spells `"link_plane_straddle"` a third time. With M3 these names are read by nothing. sure. Where else: any other K name passed as the second of a pair.
3. `second_order.rs:100` `let _ = rd;` in `second`, which then reads `rd.band`: the parameter is a `Reading` of which only the band is used, and `cusp` and `one_circle` build a `plain` reading just to pass it. sure.
4. `Link<T, R>` carries `horns` and `lobes` for both pictures, `Link::of_tangent` and `Link::tangent()` are generic over `R`, and `rest::first_order` still opens with `if !link.tangent()` on a `Link<T, Dir<T>>`. The split "by type" is carried by which entry a caller picks, not by what a point link can hold. likely.
5. `Picture` methods that only one impl can mean: `ball_of`, `point_ball` and `near` (for `Dir`: nothing, nothing, `None`); `carried` (for `Dir`: the identity, its `arc` and `q` ignored); `references` (for `Dir`: the same direction twice, so the second rung of the reference ladder is a repeat); `zero_over` (for points: the identity, its `w` ignored); and every `Dir` method ignores `p`. Eight of nineteen methods are a no-op or an identity on one side. The trait is the union of two readers' needs, not their intersection. sure of the list; the judgement is taste.
6. `Pictured` beside `Picture`, with `PointBall` beside `()`: two traits so that `Link`'s public type can name a ball without naming the crate-private readers, then `#[expect(private_bounds)]` on the impl anyway. Not how I would have done it; I have no better shape to hand. unsure.
7. Docs that still speak points on generic readers: `Sector` ("Each ray is fixed by its point `a` or `b`, at the ray's reach"), `Link::pieces` ("each piece as the two real points of the face"), `Sector::bounds` ("real points on its first ray and its last"), `Cone` ("Planes are read at any distance"). likely.
8. `Dir`'s doc says "It holds no point" three lines above the field `far: Option<Point3<T>>`. The PR body explains it; the type's own sentence contradicts its own field. sure.
9. The doors row (`link.rs` about 7466 to 7600) now asserts `builds.len() == 12` and a name count of 11 with a subtraction for `impl Fn(…) -> Distance`: it counts spellings. It would pass a thirteenth constructor taking a `Vec3` once the number is bumped, and it does not see `Departure::Rise(Vec3)` (MINOR 7). A count where the claim is a property. sure.
10. `rest::rise_sign` (`link.rs`) and `second_order::toward`: the same body, differing in the straddle name and whether the first name is a parameter. `second_order::parting` is a one-line rename of `Distance::parting_at`. sure.
11. `cover.rs` `reach_below(body, face, pivot, past_scaffolding, pass_lone)`: two positional `bool`s, three wrappers, each call site a pair of literals. taste, sure it is there.
12. `scripts/gates/cover-kind-match.readers`: the two new reasons ("a looser bound widens the arm, so more of its readings straddle their two bounds and refuse") justify a direction nothing tests (mutant E drops the bound from below and nothing goes red). A claim resting on a behaviour with no guard (Q6). sure.
13. Row docs that promise more than the row: `arm_rows::each_decision_…` says "whichever bound is long" and draws one order; `departure_feed_rows` asserts two numbers of `departure()` and no reading. sure (M4).
14. `rest::one_material` and `rest::one_material_tangent`: the brief asks whether this is a reader written twice. I think not: the shared part (`held_closed`, `sectors_material`) is shared, and the tangent entry is the extra readers. But the pair is selected by the caller, and `at_apex` and `lensed` recurse into the tangent one by name. likely fine.
15. `census.rs` about 10061: the comment on `reach` has one 110-column line mid-paragraph (rustfmt leaves comments alone); and the closure builds `unread` before it is needed. nit, sure.
16. `link.rs` at 8,074 lines now holds: the metric door, `Dir`, both fans, the corner fan, `Cone` and its readers, `Link`, the whole `rest` module (judge, meet, the apex reader, first order, lensed, sectors) and four in-file row modules (`tests`, `turn_unread_rows`, `dir_rows`, `arm_rows`) while seven other row modules live under `link/`. The new rows went into the big file. The apex reader (`at_apex`, `whole_nappes`, `off_planes`, `nesting`, `rulings_against`, about 400 lines) reads as its own module. taste; I did not read the file whole, so "what it has accumulated" is from its outline and the diff.
17. `UnitVec3::squared(m)` on a sector's `outward` inside loops (`off_planes`, `beside`, `misses`): a unit normalized again at every reading, which moves its last bit each time. Harmless to a banded sign; it is the visible cost of `outward: Vec3`. sure.

## Rubric

- **Idiom and structure: 3.** The generic readers are a real single implementation and my differential says they agree; the trait is wide and half of it is one-sided, and the fan is duplicated.
- **Test quality: 2.** Two of the three "rows that tell the designs apart" do not go red under the nearest neighbour of the lane's own mutant; the census feed's two bounds are unpinned; no fuzz reads the new picture.
- **Doc and comment honesty: 3.** The PR body is careful and discloses most deviations, but its central measurement names a base that is not main, its "no class newly refuses" is false, and `settle_at_bounds`' doc claims a monopoly it does not have.

## What I executed, and what I only read

Executed (own target dirs outside the worktree; `Compiling topo` seen for each tree):
- A verdict logger on both trees (`probes/instr.py`), base `2417cd6b9a` against head: topo `ci` set, 4,723 and 4,727 tests, 200 self-touch verdicts and 17,826 gathered-cone readings compared.
- A battery of 3,800 own bodies on both trees (`probes/battery.rs`): 93 moves.
- Two targeted body probes on both trees (`probes/ball.rs`, 3 bodies; `probes/class.rs`, 12 bodies).
- Five reader probes on the head (`probes/probe.rs`, p1 to p5) and one two-picture differential (`probes/fuzz.rs`, 400 cones, 16,000 probes).
- Twelve mutants, each against the topo `ci` set (4,726 tests): 4 killed, 8 survive.
- 21 slow source walks on the head, the 6 that failed again on the base with one sibling; clippy in both demos.

Not executed: any ε but the default; the `Interval` lane for my own bodies (the fixtures I varied are `f64`; the suite's Interval rows ran inside the `ci` set); sweep, verbs, pncad; a cone-apex, nested-nappe or torus body of my own; the `on_carrier` body; `scripts/run-gates.sh`.

Read only: `picture.rs` and `second_order.rs` whole; the 2,165-line diff of `link.rs`; the diffs of `census.rs`, `cover.rs`, `extent.rs` and the gate pins; the unit's row, the second unit's row, the censusread row, the appended note; the rulings of 11:33Z to 13:51Z; the approved sentences on both branches. The row files' diffs (`apex_rows`, `lens_rows`, `second_order_rows`, `tangent_rows`) were skimmed, not read line by line.
