# Review of PR 9767 — the face-pair door (U1b), frozen head `b72f9938aa`

Reviewer lane, against the brief `briefs/review-face-pair-door.md` @ `ee59fcc160`.
Checkout: `git rev-parse HEAD` = `b72f9938aa8ef15869b5b2f5ff46bdc80362b60a` (no checkout needed).
Base (PR base = merge base): `a147c6195c`, built in its own worktree and target dir
(`/home/user/review-target-base`); head in `/home/user/review-target`; a third target
dir for the demo walk. `Compiling topo` seen in each build log before any run was trusted.

Isolation: I read no other review of this PR, no review branch, no PR comment
summarising one, and no `analysis/` branch. I glimpsed none.

## Verdict

**NOT-MERGEABLE-AS-IS.**

The door itself is mostly sound and carefully built: every mutant I planted on a
soundness path in the door, the mint and the tilt went red except two. But:

1. the door proves `Two` at a point that is in neither face when the placement door and
   the face's cover disagree about which side of the loop the face is. `with_inside`
   then hulls the cover with the point instead of refusing. The PR's own class-C
   cylinder evidence ("the point inside brings Two back to base's k=10") is exactly this
   artifact (MAJOR-1);
2. the hosted run on the frozen head is red in two places this PR causes and the body does
   not mention: a new geom-brep row fails at ε 1e-12, and the demo tour's walk at
   ε 1e-12 has a wall whose refusal moved (green on base `a147c6195c`, red on head).
   The lint job is also red on the PR's own analysis scripts, which means fmt, clippy
   and the gates never ran in CI on this head (MAJOR-2, MINOR-1).

## Findings

### MAJOR

**MAJOR-1. A `Two` proved at a point of neither face, where the placement door reads the face as its complement.**
`crates/topo/src/contain.rs` `inside_point`; `crates/geom-brep/src/extent.rs` `Reach::with_inside`;
`crates/topo/src/boolean/carrier_pair/verdict.rs` `read` step 8.
I used the row's own second case: two half-turn cylinder walls of length 1
(`cyl_wall_sheet`, `|u| ≤ π/2`, `|z| ≤ 0.5`), the second's axis tilted kε about y.
Every point of either wall stands at most `θ·|z|·cos u ≤ 0.5θ` off the other carrier.
At k = 10, 12 and 15 that is 5ε, 6ε and 7.5ε, in band (K = 10). Yet the door answers
`Two`, holding the point `(1, 0, 1)`, which lies outside the wall (z = 1 > 0.5).
The cause is that the placement door reads this wall as its complement. For the wall
`u ∈ [−0.3, 0.3]`, the wall's own middle `(1, 0, 0)` is placed `Trim(Some(Out))`, while
azimuth ±0.5 and points at z = ±0.65 are placed `Trim(Some(In))` and minted.
Meanwhile the wall's region (`face_region`, cover aabb z ∈ [−0.5, 0.5], x ≥ 0) reads the
patch. `Reach::with_inside` then hulls the cover with the minted points, so the
contradiction between the two readers of one face is absorbed and never refused.
The face is not valid at rest: `finish` refuses it with `CurvedSenseInverted`. Tier 1
(`validate`) passes it, and the door reads mid-operation bodies, which are never
finished. So the hole is reachable on any body whose curved face's sense and loop
disagree, a state the at-rest gate exists to catch.
Two consequences:
(a) C1 is falsified for that input.
(b) The body's class-C table is wrong. Its row "cylinders … Two ≥10", and the sentence
"the point inside a face brings their Two back to base's k=10", rest on this artifact.
On a correctly oriented pair, k = 10–19 should read in band, as the cubes do.
The analysis probe `fpd_probe.rs` builds the first wall with the inverted sense, as mine
does: only the second wall's sense is flipped.
Confidence: **sure** for the demonstration, **likely** that the class-C cylinder row is
an artifact for this reason.
**DEMONSTRATED.** Command and output:
```
CARGO_TARGET_DIR=/home/user/review-target cargo test -p topo --lib -- review_cylinder_two --nocapture
RCYL k=8  Ok(Err(Undecided { coincidence: Undecided(..
RCYL k=10 Two at Point3 { x: 1.0, y: 0.0, z: 1.0 } floor/eps=10.000 on_a_wall=false truth/eps=5.000 K=10
RCYL k=12 Two at Point3 { x: 1.0, y: 0.0, z: 1.0 } floor/eps=12.000 on_a_wall=false truth/eps=6.000 K=10
RCYL k=15 Two at Point3 { x: 1.0, y: 0.0, z: 1.0 } floor/eps=15.000 on_a_wall=false truth/eps=7.500 K=10
RCYL k=20 Two at Point3 { x: 1.0, y: 0.0, z: 0.5 } floor/eps=10.000 on_a_wall=true  truth/eps=10.000 K=10
panicked: Two proved at a point of neither wall: [(10.0, (1,0,1)), (12.0, (1,0,1)), (15.0, (1,0,1))]
RSHEET finish=Err("NotFinished { findings: [.., CurvedSenseInverted { face: FaceKey(2v1) }] }")
RSHEET validate=Ok(())
RSHEET wall cover aabb=Aabb { min_x: 6.1e-17, min_y: -1.0, min_z: -0.5, max_x: 1.0, max_y: 1.0, max_z: 0.5 }
RSHEET face FaceKey(2v1) inside=[(-0.707,0.707,0), (-0.243,-0.970,0), (1,0,1), (-0.243,0.970,0), (1,0,-1)]
RDBG u=(-0.3,0.3) probe az=0 placement=Trim(Some(Out)); az=±0.5 placement=Trim(Some(In)) minted=true
```
The rows are under "Probe code" below (`review_cylinder_two_stands_on_a_point_of_a_face`,
`review_sheet_validity_and_drum_inside`, `review_debug_seam_wall`). The valid seamed drum
and the bicylinder lunes mint only points inside their faces (checked by my own
membership tests, not by the placement door).

**MAJOR-2. The hosted run on the frozen head has two reds this PR causes, and the body reports neither.**
(a) `crates/geom-brep/src/claim/rows.rs` `radii_that_differ_read_as_the_datum_widened_by_the_tilt`,
a row this PR adds, fails at ε 1e-12. Its floor reads `18.000045898ε` against the cap
`18ε·(1 + 1e-6)`. The excess is rounding at radius 1 (about 5e-17 m), which is more than
1e-6 of 18ε at ε 1e-12. CI `test (kernel)`, job 157966601946:
`FAIL [eps 1e-12] geom-brep claim::rows::radii_that_differ…`. Reproduced locally:
`CAD_TOLERANCE_EPS=1e-12 cargo test -p geom-brep --lib -- radii_that_differ` → panics at
`rows.rs:1129`, `18.000045898247663`.
(b) `demos (tour walk at eps 1e-12)`, job 157966602104, is red on head (reproduced
locally on the clean head) and green on base `a147c6195c`, run 50525928072. Klein wall 3 ("join the loop to the bulb (annular mate)")
now refuses `SplineCrossingUnsettled { operand: A, edge: EdgeKey(14v1), face: FaceKey(3v3), why: Floor }`
instead of the pinned `GermFrameUnsupported` (cone × NURBS). The probe calls this "the
wall MOVED". The diff from base is this PR alone (its one merge brings `a147c6195c`
itself in), so the PR moved a refusal on a demo body at ε 1e-12, and the body's
"Newly refusing (or answering differently)" classes do not account for it. I have not
classed the move (which pair, which door) myself.
The body's "What I ran locally" covers the workspace suite at the default ε only, plus
clippy of `demos/tour`; neither 1e-12 red would show there.
Confidence: **sure** for (a); **sure** that (b) is red on head and green on base,
**likely** that the door change is the cause.
**DEMONSTRATED** (CI rows, and local repros of (a) and (b) on head).

### MINOR

**MINOR-1. The lint job is red on the PR's own Python, so fmt, clippy and every gate went unrun in CI on this head.**
`analysis/oneround/face-pair-door/door_tally.py`, `mutants.py`. ruff reports 5 errors
(E401, E702 ×2, RUF005, E741): `check-python-lint FAILED: 178 of 178 … ruff exit 1`, job
157966602195. That step stops the job, and fmt, clippy and the gate scripts come after
it. The body's "Gates: `scripts/run-gates.sh` exits 0" and its clippy claims are
therefore local-only. Confidence: sure.

**MINOR-2. The known-point fence now passes a call it used to catch: a turbofish or an alias.**
`scripts/gates/known_point_fence.py` `main` (the `call` regex). The match is now
`\b<Owner>::<name>\s*\(`, so `Reach::<T>::of_face_region(` (and `R::of_face_region(`
through `use … Reach as R`) is not seen. The base matched `::of_face_region(`, which
covers both. Clippy still demands an `#[expect]`, but the gate's own job, checking that
the reason is a `known-point:` reason, is skipped for these spellings. Neither of the two
new selftest cases can see this. Confidence: sure.
**DEMONSTRATED** (plant in a scratch worktree of head). I changed `face_reach.rs:237` to
`Reach::<T>::of_face_region(` with `reason = "cover-reader: examines anything"`.
Head gate: `known-point-fence OK … problems=0`, rc 0.
Base gate on the same tree: `UNREASONED crates/topo/src/face_reach.rs:237`, rc 1.
(Base also reports `UNLISTED Reach::placed`, because it cannot read owners.)

**MINOR-3. An `InsidePoint` does not carry which face it is inside, so any reach can take it.**
`crates/geom-brep/src/extent.rs` `InsidePoint`, `Reach::with_inside`. The token is `Copy`
and holds no face identity. `with_inside(&self, inside: &[InsidePoint<T>])` accepts any
token for any region. My mutant M5 hulls the decided face's inside points into every face
of the seat (moved faces included). It **survives** every row of `node_probe_rows`,
`carrier_pair::verdict`, `lever_rows`, `glued_pair_rows`, `merge_faces` and the two tier-3
rows (103 passed; the 2 failures are my own red probes). "Known on its reach" is held by
the one caller's loop, not by the type, and no row pins it on the moved-face path.
Confidence: sure (the mutant), likely (that it matters: a glued lens with moved faces).

**MINOR-4. Class B is wider than the body says: long slivers, not only "faces a few band-widths across".**
I used two strips of length 1, 11ε or 13ε wide, folded about their shared long edge at
20°, 45° or 160°. Base reads them `Distinct`; head reads them
`Undecided { coincidence: Unread }`, at all three ε. At 20ε or 40ε wide (45°), and at
90°, both read `Distinct`. So the new class is a face whose width × sin(fold) is under
Kε, of any length. A face narrower than Kε cannot be built at all: the edge's span is
refused in band, `interval_span_forward`. Under Ev's word on PR 8299 this is probably
fine, since nobody writes a 1.1–1.3 Kε-wide face on purpose, but the body's class B
should say "a few band-widths wide", not "across". Confidence: sure (measured).
The same probe found a 13ε strip folded at 1° moving base `Distinct` → head `SameOpposite`,
with the union now built. That is sound by the claims (every point within 0.23ε), and
the same kind as class D.

**MINOR-5. Reader not named by the body (SILENT): `census.rs` patch confirm, `:11897`.**
`crates/topo/src/census.rs`, the face-face patch check (the arm after
`planar_face(..) && planar_face(..)`). It sends `Ok(Err(Undecided{..}))` to
`confirm_patch` and `Ok(Err(Escalated{..}))` to `ValidationError::CensusEscalated`. The
door no longer escalates on curved pairs (its only `Escalated` now is the plane
orientation, and this arm is the non-planar one). So every curved pair that base
escalated now takes `confirm_patch`, and an unread pair
(`CoincidenceMeasure::Unread`, no point inside either face) is treated as "a patch,
which the patch door reads". The body's reader list names `census.rs` `:2437`, `:7096`
and `in_plane.rs`, but not this arm. Confidence: likely (by inspection; I built no
declared-patch body to show the different error).

**MINOR-6. The tilt's far distance read from the site alone survives: the second `from` point is unpinned.**
`crates/geom-brep/src/claim.rs` `Tilt::range_over`. Mutant M10 (`self.from[..1]`)
**survives** geom-brep's 22 `claim` rows. The answering point (the first axis's foot, the
first apex) is what makes the bound sound when the site lies off the first carrier's
form. That gap is second-order for nearly parallel axes, but nothing would see it go.
Confidence: sure (the mutant), unsure (whether any reachable pose depends on it).

**MINOR-7. geom-brep's own claim rows do not pin the tilt's width; only topo's torus lever rows do.**
`crates/geom-brep/src/claim.rs` `range_over`. Mutant M4 (`half = rate·far`, the width
dropped) is unsound for tori: datum 0 and rate 0 give the range `[0, 0]`, which meets
any cover range that straddles zero and proves `AllZero`. It **survives** all 22
geom-brep `claim` rows. It is killed in topo by 4 torus `lever_rows`, and by 2 tier-3
rows through the `Disjoint` `unreachable!` (see NOTE-1). A claim-level row is offered
below (`review_a_torus_moved_past_the_band_proves_no_all_zero`). Confidence: sure.

### NOTE

**NOTE-1. `Disjoint` is an `unreachable!` whose message blames the bounds, though the measured cause is a face off its declared carrier.**
`verdict.rs` `read` (`AllRefused::Disjoint(gap) => unreachable!(…)`, doc "# Panics … one
of the two is wrong"). The PR's own row `two_bounds_that_miss_are_refused_never_decided`
gets `Disjoint` from a face held "on" a sphere it does not lie on. The door hands
`Tilt::between` the face's description, and never checks that the face lies on it.
Mid-operation and corrupt bodies therefore panic here with a message about bound
arithmetic. A wrong tilt bound panics here too: M4 panics the tier-3 rows at
`verdict.rs:475`. Fail-loud is house style; the message misleads. Confidence: likely.

**NOTE-2. An unsigned `Two` is reported as a positive sign.** `contact_verify.rs`
`rest_pair_verdict`, `Some(Positive) | None => Sign::Positive`. A Some door floor read
(spindle, spline) has no side, and the `RestRuling.by` it fills invents one.
Confidence: likely.

**NOTE-3. Two identical surface descriptions can read `Two`.** The control row of
`merge_faces::tests::a_torn_adjacency_lookup_panics_naming_its_key` moved from
`Some(Ok(true))` to `Some(Ok(false))`: two adjacent cube faces given one plane record now
read two carriers, because each face's vertices stand off the plane both describe. It is
honest about the faces, and odd as a carrier relation (`Distinct` for one record). It
only arises on a corrupt body. Confidence: sure (read in the diff).

**NOTE-4. The orientation arm is "the first face of seat 0" in key order, which on a glue's moved side can be a moved face, not the decided one.**
`verdict.rs` `read`, `held[0].faces.first()`. Planes only. Confidence: likely.

**NOTE-5. `Placed` is inferred from whether a margin came back, not from which pass placed the point.**
`contain.rs` `inside_point`: `placed(margin.is_some())`. `CurvedBoundary` is also any
curved `In` that happened to return a margin. The plane's own on-plane decision margin
(`CARRIER_PAIR_INSIDE_POINT`) is decided and then dropped, so for a plane point "the
margin recorded" is not the margin read. Confidence: likely.

**NOTE-6. The brief's premise check.** The brief's six row mutants and the body's five
inside-point mutants are as described. I re-planted three of them in my own shapes
(off-carrier minted, step off the face, unread never), and all went red. The one
premise I would correct is the body's class C for cylinders (MAJOR-1).

## Per claim

- **C1, no `Two` without a known point past the band: falsified.** MAJOR-1 shows a `Two`
  at `(1, 0, 1)`, outside the face, on a curved face whose sense the at-rest gate refuses
  but tier 1 passes. On valid bodies (drum, bicylinder lunes, plane L, U and comb faces,
  a holed top) every minted point is in its face. A `Two` holding a point of neither
  face is still impossible by construction; the hole is a point "of" a face by the
  placement door's reading only.
- **C2, the inside point is inside: falsified for an inverted-sense curved face, stands
  (executed) on the valid faces I tried.** No other constructor, `Default` or
  deserialisation exists: `Clone`/`Copy`/`Debug` only, private fields, `placed` fenced by
  clippy and the gate. The face with a hole (window middle in the hole), non-convex L
  and U plane faces (middle at the reflex vertex, and in the notch), a comb with a 0.05
  gap, the lunes and the seamed drum all mint only inside (my own membership tests).
  The cylinder wall across the seam fails, and that is MAJOR-1's inverted fixture.
  The margin recorded is not the plane's on-plane margin (NOTE-5). The token is not tied
  to its face (MINOR-3).
- **C3, what newly refuses is what the body says: partly falsified.**
  - Executed at all three ε, base and head (table below). The cubes match the body
    (head One ≤1.5, in band 2–19, Two ≥20; at 1e-6, k = 20 in band).
  - The cylinder windows match the body, but head's `Two` at 10–15 is MAJOR-1's
    artifact.
  - Class B is wider than stated (MINOR-4). The demo wall 3 move is unclassed (MAJOR-2b).
  - Class E (read): the sample `wedge_flush_on_a_block_top`, `offer_rows::the_in_band_wedge…`
    and `contact9_side_codes` shows the same refusal reaching the user. The corner
    refuses on its own reading, and the glue margin is now read off `Undecided`'s
    reported margin.
  - Class C's rod row and the editor-core and sweep tallies were not run.
  - The angle-rung offer (read): the bent-neighbour bodies now read `CoplanarNeighbours`
    on the claims' margin. I found no body for which the rung's offer was the only
    useful advice.
  - Tallies' coverage (read): `door_meter.py` wraps `verdict::read` itself, so every
    door call is counted; the ladder's remaining callers (editor replay) are not the
    door.
- **C4, the readers: stands (read) for those the body lists; one SILENT reader**
  (MINOR-5, `census.rs:11897`). glue (both arms: in band and unread are "left to the
  stage"; `Two | TwoKinds` take `distinct`), contact_verify (NOTE-2), `census.rs`
  `:2437`/`:7096`/`:7268`/`:12984`, `in_plane.rs`, `holdings::on_carrier`,
  `reduce::parents_distinct_from`, `merge_faces::pair_continues`, the three rim doors,
  `one_record` and `editor-core` replay all read `One` only, or `Distinct` only, or route
  every refusal to the same arm as in band. None reads an in-band refusal as apart.
- **C5, the tilt door: stands (executed, with gaps).** Datum at the derived site (their
  mutant), ends swapped (their mutant), and width (M4) and datum sign (M9) are red. The
  answering point (M10) survives (MINOR-6). I proved each kind's bound by hand: sphere,
  cylinder (`line_tilt = 2 sin(θ/2) ≥ sin θ`), cone (`ρ·sin(θ+Δα) ≤ ρ(2 sin(θ/2)+|Δα|)`;
  the cone is the complete locus, so the unoriented axis is right) and torus (the
  global displacement). The cover misses no part of a valid face; on an inverted face
  the cover and the placement disagree (MAJOR-1).
- **C6, the mutants: stands (executed), two survivors.** Mine: M1 step ×25 off the face
  → 5 red; M2 `OffCarrier` minted → 1 red; M2b boundary minted → 5 red; M3 unread never
  → 2 red; M4 width dropped → 6 red in topo, 0 in geom-brep; M9 datum sign → 1 red;
  M5 wrong reach → **survives**; M10 far from the site only → **survives**.
- **C7, standing rules: stands (read).** No f64 rounding allowance: `met` hulls only a
  gap the band decides Zero. `with_inside` hulls with points the placement placed,
  which is the PR 9596 amendment; MAJOR-1 is where that placement is wrong. The new
  refusal texts (merge scan, maximal-faces gate) give no ε advice.
- **C8, the gates: falsified, one regression** (MINOR-2, demonstrated). `face_witnesses`
  did move out of the engine (`face_reach.rs`). The tilt reads the reach once, outside
  the kind arms. The two new selftest cases each can fail.
- **C9, the run: falsified.** Hosted run 51149354193: lint red (MINOR-1; fmt, clippy and
  gates not reached); test (kernel) red with the PR row at 1e-12 (MAJOR-2a) beside
  main's `enclosure_mints`; slow set red only on main's two (`offer_rows::every_withdrawn…`,
  `square_search`); demos (tour walk at eps 1e-12) red (MAJOR-2b), green on base. Every
  other job is green or skipped.

## Spec deviations

All 15 in the body are reported. My judgement on two of them:
- **11 (where the inside point is looked for).** This is where MAJOR-1 enters, through
  the placement reading rather than the candidates.
- **12 (a plane's point carries no margin).** True of the `InsidePoint`, but the plane
  decision's margin is dropped, not absent (NOTE-5).

**SILENT** deviations:
- the `census.rs:11897` routing (MINOR-5);
- the moved demo refusal at 1e-12 (MAJOR-2b);
- the class-B scope (MINOR-4).

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only partly: I read `verdict.rs` end
to end, not the largest file touched (`boolean/mod.rs`, about 12k lines).

- **S1 (Q1), `contain.rs` `inside_point`.** Re-implements `face_placement`'s plane
  arm, which sits 80 lines above it: decide `plane_offset` under a named predicate, then
  `placement_unheld`. `face_placement(body, face, q, band, CARRIER_PAIR_INSIDE_POINT)`
  is the same reading. There are two spellings of "a point on a plane face's plane,
  then placed". Sure.
- **S2 (Q1), `claim.rs` `readable()`.** "Mirroring `ladder::decided`" (the body's word)
  makes a second home for the non-finite poison rule, now applied in the claim doors
  separately from `CoincidenceMeasure::decide`. Likely.
- **S3 (Q1), `carrier_eq.rs` `carrier_orientation`.** Restates the orientation the
  ladder already derives (`data_rungs(.., *w1 == *w2, ..)`,
  `plane_eq::orientation`). The door now asks the orientation from a second function
  that must agree with the ladder's `Holds { relation }` by hand. Likely.
- **S4 (Q1), `face_reach.rs` `inside_candidates`.** Re-derives the boundary's points
  (vertices via `face_witnesses`, and each edge's `t0`, middle and `t1`) that
  `face_region` has already placed as the reach's known points, instead of reading them
  off the region. Two lists of "a face's boundary points" can drift. Likely.
- **S5 (Q2/Q7), `verdict.rs` `read`.** About 150 lines with nine numbered steps in the
  body and a 30-line doc that narrates them. The control flow (early `Two`, a claims
  loop with three accumulators, `every`, `in_band`, then a second pass rebuilding
  `Held`) would read better as two functions, claims and the inside pass. The
  `unreachable!`s on `in_band`, the `try_into` and `first()` are invariants held by the
  loop's shape, not by types. Likely.
- **S6 (Q3), `node_probe_rows::a_lune_knows_points_inside_it_on_its_carrier_and_none_off_it`.**
  This and `a_sphere_cap_knows…` check that points are minted and placed on the
  carrier, but never that they lie in the face by any reader other than the placement
  door. On MAJOR-1's inverted face they would pass with every point outside. Sure.
- **S7 (Q3), `claim::rows::radii_that_differ…`.** Bounds a floor's excess with a
  relative `1e-6` at every ε, so it goes red at 1e-12 on rounding (MAJOR-2a). Sure.
- **S8 (Q3), `claim::rows::every_kind_the_tilt_door_reads…`.** Each kind's
  twin is moved 0.3ε, where a range of `[0, 0]` (width dropped, M4) also decides Zero. The
  row cannot see the width go. Sure.
- **S9 (Q1), the door's in-band refusal is still called `Escalated` one layer up.**
  `contact9_side_codes::a_wedge_sweep_bridges_then_escalates_then_contradicts` labels
  `ContactRefusal::Escalated` "escalated". The door underneath now says `Undecided` (in
  band) and never escalates there. One refusal has two names across one call, and the
  contact layer's name describes a rung that is gone. Likely.
- **S10 (Q4).** The rows `the_must_carry_rule…` and `the_second_order_band…` now "take
  apart" `PairInsideUnknown` findings by name. A row built to pin one thing absorbing a
  new refusal class into its allowed set is the shape that hides the next move. Unsure.
- **S11 (Q5), `extent.rs` `InsidePoint` doc.** "Records how it was placed and the
  margin that decided it". The `Placed` kind is a proxy and the plane margin is dropped
  (NOTE-5). Likely.
- **S12 (Q5), `verdict.rs` `read`'s "# Panics".** Says only a wrong bound can trip it;
  a face off its described carrier does (NOTE-1). Likely.
- **S13 (Q6).** Deviation 2 ("first point past the band, not the farthest") feeds
  `SomeNonzero::margin` into `RestRow::TwoCarriers` as "the margin". A reader of that
  margin gets an arbitrary witness's margin, not the pair's, and nothing schedules
  revisiting it. Unsure.
- **S14 (Q6).** The body's tallies, the class-C windows and "carrier clone 120 B / 344 B,
  no Arc" are measurements with no guard or register beside them. The `fpd_probe.rs`
  probe is `#[ignore]`d analysis, not a row, so class C's windows can move silently
  (and did: MAJOR-1). Likely.
- **S15 (Q7), `with_inside` hulling instead of checking.** A point a placement decided
  inside a face should already be inside that face's cover; hulling turns a disagreement
  into a silently larger reach. A fail-loud containment check is what I would have
  written. Sure (taste plus MAJOR-1).
- **S16 (Q7), `face_inside`.** Swallows `with_inside`'s `Err` (`Err(_) => Arc::clone(reach)`
  in `read`), so a non-finite candidate is dropped silently rather than refused, in a
  fail-loud codebase. Likely.
- **S17 (Q1 sweep, class).** The fix closes "a definite sign levered past the faces",
  and mints a fresh lever: the orientation is levered at the first face's ball
  (`reach.ball().lever()`), a ball the rest of the door no longer uses. The same shape
  is worth sweeping in `one_record::region_bound` (kept, deviation 8) and in the editor
  replay's `carrier_pair_arm`, both still on the ball. Unsure.

## Rubric

- **Idiom and structure: 3/5.** Clean types (`Tilt`, `InsidePoint`, `Placed`) and one
  fenced mint. `read` is long, the plane on-carrier check is duplicated (S1), and the
  invariants are held by loop shape.
- **Test quality: 3/5.** Most soundness mutants are killed and two new rows were added
  for a first-round survivor. But no row checks that an inside point is in its face by
  an independent reader (S6), two mutants survive (M5, M10), the width is pinned only in
  topo (S8), and a new row is ε-fragile (MAJOR-2a).
- **Doc and comment honesty: 3/5.** Deviations are thorough and openly listed. But class
  C's cylinder line is an artifact, the local run omits the 1e-12 reds, class B's scope
  is understated, and the `# Panics` text is misleading.

## What I executed and what I only read

Executed:
- **Builds.** Head (geom-brep, topo), base topo, a probe crate at each, and the
  demo-tour build (see below).
- **Door rows on head.** topo lib, filtered (`carrier_pair node_probe_rows lever_rows
  glued_pair_rows offer_rows refusal_routes merge_faces tier3`, with ignored): 305 pass,
  1 fail (main's `every_withdrawn…`). topo `--test all`, filtered (`a_definite_sign
  contact9 review_m2_pr3 wedge_flush recourse_roster`): 31 pass. geom-brep lib
  (`claim extent carrier_eq plane_eq`): 121 pass.
- **Probe battery** `review_fpd` at ε 1e-9, 1e-12 and 1e-6, base and head:
  - 12 cube poses and 9 cylinder poses;
  - 11 natural bodies (slivers 11–40ε wide at 1°–160°, a tiny pair, a tiny face beside a
    large one, a narrow chamfer beside a top);
  - 32 poses × 3 ε × 2 sides = 192 readings, plus union outcomes for the cubes and
    natural bodies.
- **Inside-point membership** on head: 4 rows, 8 faces (L, U, comb, holed top, 4 lunes,
  3 seam walls, drum). 3 rows pass; the seam-wall row is red on the inverted fixture
  (MAJOR-1). Plus the cylinder-`Two` row (red, MAJOR-1) and the validity row.
- **Claim row** for the width: green on head, red under M4.
- **Mutants.** 8 planted (M1, M2, M2b, M3, M4, M5, M9, M10; M4 run in geom-brep and in topo): 6
  red, 2 survive.
- **Gate plant.** 1 (MINOR-2), head and base gate scripts.
- **CI.** Hosted logs read job by job: lint, kernel, slow set, demo walk; base's run
  compared.
- **Local repro of the 1e-12 row:** red.
- **Demo-tour walk at 1e-12.** Built locally in its own target dir and run with `CAD_TOLERANCE_EPS=1e-12 cargo test --profile ci-tour --test all -- eps_regression::tour_runs_green_at_eps_1e_12 --exact` on the clean head: **red**, the same wall 3 move as CI (`SplineCrossingUnsettled { operand: A, edge: EdgeKey(14v1), face: FaceKey(3v3), face_of: B, why: Floor }`, 292.6 s). Base not run locally (green in its CI run 50525928072).

Read only: the readers in C4; class E's sample; the angle-rung offer; the meter; the
refusal texts; the tilt bounds per kind (proved by hand, not run); PR 7948's claims and
PR 9596's body and comments. Not run: sweep, editor-core and step-import tallies, the rod
row, the workspace suite at 1e-12, the full slow set, clippy and fmt.

### Base against head, the door's answer (`carrier_pair_relation`), all three ε

| pose | base | head |
|---|---|---|
| cubes k=0.5 / 1 | One | One |
| cubes k=1.5 | Escalated(Parallel) | One |
| cubes k=2–14 | Escalated(Parallel) | in band |
| cubes k=15–19 | Two | in band |
| cubes k=20 | Two | Two (1e-6: in band) |
| cubes k=30 | Two | Two |
| cylinders k=0.5 | One | One |
| cylinders k=1–1.5 | in band | One |
| cylinders k=2–5 | in band | in band |
| cylinders k≥10 | Two | Two (k=10–15 at a point off the face, MAJOR-1) |
| sliver 11ε / 13ε at 45°, 13ε at 20° and 160° | Two | **Unread** |
| sliver 13ε at 1° | Two (union Escalated) | One (union built) |
| sliver 20ε, 40ε at 45°; 13ε at 90° | Two | Two |
| tiny 13ε pair at 45° | Escalated(Parallel) | Escalated(Orientation) |
| 13ε face beside a 1×1 face, 45° and 135° | Two | Two |

## Probe code

### `crates/topo/tests/review_fpd.rs` (add `#[path = "review_fpd.rs"] mod review_fpd;` to `tests/all.rs`)

```rust
//! REVIEW PROBE (PR 9767): the face-pair door's reading of the row's own
//! smallest cases and of a few bodies written naturally, base and head.
//! One `RPROBE` line per pose. Run at each ε with
//! `CAD_TOLERANCE_EPS=<e> cargo test -p topo --test all -- --ignored review_fpd --nocapture`.
#![allow(clippy::expect_used, clippy::panic, clippy::print_stderr, clippy::unwrap_used)]

use geom_core::{Band, Point3, Tol};
use topo::boolean::carrier_pair_relation;
use topo::construction::Construct;
use topo::test_support::{CylFrame, cyl_wall_sheet, face_facing, finished, mapped_cube};

fn door<T: std::fmt::Debug, E: std::fmt::Debug, U: std::fmt::Debug>(
    r: &Result<Result<T, E>, U>,
) -> String {
    match r {
        Ok(Ok(rel)) => format!("{rel:?}"),
        Ok(Err(e)) => {
            let s = format!("{e:?}");
            let head: String = s.chars().take(60).collect();
            head.replace(char::is_whitespace, "")
        }
        Err(u) => format!("unread:{u:?}"),
    }
}

/// Row's case 1: two unit cubes stacked, the upper turned by θ = kε about
/// the line through the shared face's centre along x.
#[test]
#[ignore = "review probe"]
fn review_fpd_cubes() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for k in [0.5, 1.0, 1.5, 2.0, 3.0, 5.0, 10.0, 14.0, 15.0, 19.0, 20.0, 30.0] {
        let theta = k * band.zero();
        let (s, c) = theta.sin_cos();
        let lower = finished("lower", mapped_cube(|x, y, z| Point3::new(x, y, z), tol), tol);
        let upper = finished(
            "upper",
            mapped_cube(
                move |x, y, z| {
                    let (dy, dz) = (y - 0.5, z);
                    Point3::new(x, 0.5 + c * dy - s * dz, 1.0 + s * dy + c * dz)
                },
                tol,
            ),
            tol,
        );
        let read = carrier_pair_relation(
            &lower,
            face_facing(&lower, 1.0),
            &upper,
            face_facing(&upper, -1.0),
            band,
        );
        let union = match topo::union(&lower, &upper, tol) {
            Ok(_) => "built".to_string(),
            Err(e) => format!("{:?}", e.kind()),
        };
        eprintln!("RPROBE cubes eps={:e} k={k} door={} union={union}", band.zero(), door(&read));
    }
}

/// Row's case 2: two unit cylinder walls of length 1, the second's axis
/// tilted by θ = kε.
#[test]
#[ignore = "review probe"]
fn review_fpd_cylinders() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let half = core::f64::consts::FRAC_PI_2;
    for k in [0.5, 1.0, 1.5, 2.0, 3.0, 5.0, 10.0, 20.0, 30.0] {
        let theta = k * band.zero();
        let mut a = topo::Body::<f64>::new();
        let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(1.0), (-half, half), (-0.5, 0.5), tol);
        let mut b = topo::Body::<f64>::new();
        let fb = cyl_wall_sheet(&mut b, CylFrame::tilted(1.0, theta), (-half, half), (-0.5, 0.5), tol);
        let sense = a.get_face(fa).unwrap().sense;
        b.set_face_sense(fb, !sense).unwrap();
        let read = carrier_pair_relation(&a, fa, &b, fb, band);
        eprintln!("RPROBE cylinders eps={:e} k={k} door={}", band.zero(), door(&read));
    }
}

/// A box `[0,1] × [0,w] × [-1,0]` whose top is a strip `w` wide, and a
/// second box hinged on the strip's `y = 0` edge, turned by `phi` about
/// x, its bottom the same strip turned. Natural-body probes: a sliver
/// pair (both strips a few band-widths wide, long), a tiny pair, and a
/// tiny strip beside a large face.
fn hinged(w1: f64, w2: f64, len: f64, phi: f64, tol: Tol) -> (topo::AtRestBody<f64>, topo::AtRestBody<f64>) {
    let lower = finished(
        "lower",
        mapped_cube(move |x, y, z| Point3::new(len * x, w1 * y, z - 1.0), tol),
        tol,
    );
    let (s, c) = phi.sin_cos();
    let upper = finished(
        "upper",
        mapped_cube(
            move |x, y, z| {
                let (yy, zz) = (w2 * y, z);
                Point3::new(len * x, c * yy - s * zz, s * yy + c * zz)
            },
            tol,
        ),
        tol,
    );
    (lower, upper)
}

#[test]
#[ignore = "review probe"]
fn review_fpd_natural() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let e = band.zero();
    let cases: [(&str, f64, f64, f64, f64); 11] = [
        ("sliver11e_45deg_len1", 11.0 * e, 11.0 * e, 1.0, 0.785),
        ("sliver13e_45deg_len1", 13.0 * e, 13.0 * e, 1.0, 0.785),
        ("sliver20e_45deg_len1", 20.0 * e, 20.0 * e, 1.0, 0.785),
        ("sliver40e_45deg_len1", 40.0 * e, 40.0 * e, 1.0, 0.785),
        ("sliver13e_20deg_len1", 13.0 * e, 13.0 * e, 1.0, 0.349),
        ("sliver13e_90deg_len1", 13.0 * e, 13.0 * e, 1.0, 1.5708),
        ("tiny13e_45deg", 13.0 * e, 13.0 * e, 13.0 * e, 0.785),
        ("tiny13e_beside_large_45deg", 1.0, 13.0 * e, 1.0, 0.785),
        ("chamfer13e_beside_top_135deg", 1.0, 13.0 * e, 1.0, 2.356),
        ("sliver13e_1deg_len1", 13.0 * e, 13.0 * e, 1.0, 0.01745),
        ("sliver13e_160deg_len1", 13.0 * e, 13.0 * e, 1.0, 2.79),
    ];

    for (name, w1, w2, len, phi) in cases {
        let (lower, upper) = hinged(w1, w2, len, phi, tol);
        let read = carrier_pair_relation(
            &lower,
            face_facing(&lower, 1.0),
            &upper,
            face_facing_any(&upper, phi),
            band,
        );
        let union = match topo::union(&lower, &upper, tol) {
            Ok(_) => "built".to_string(),
            Err(e) => format!("{:?}", e.kind()),
        };
        eprintln!("RPROBE natural eps={e:e} case={name} door={} union={union}", door(&read));
    }
}

/// The upper box's bottom face: the plane face whose outward normal is
/// nearest `(0, sin φ, -cos φ)`.
fn face_facing_any(body: &topo::Body<f64>, phi: f64) -> topo::FaceKey {
    let want = geom_core::Vec3::new(0.0, phi.sin(), -phi.cos());
    let score = |f| match topo::face_normal::face_carrier_desc(body, f) {
        Some(geom_brep::CarrierDesc::Plane(geom_brep::PlaneDesc { normal, .. })) => normal.dot(want),
        _ => -2.0,
    };
    body.faces()
        .map(|(k, _)| k)
        .max_by(|&a, &b| score(a).partial_cmp(&score(b)).unwrap())
        .unwrap()
}
```

### In-crate rows (appended to `crates/topo/src/boolean/node_probe_rows.rs`, which holds `bicylinder`)

```rust
// ---- REVIEW PROBE (PR 9767): every point minted inside a face lies in it,
// checked by a membership test of the probe's own, not the placement door.

fn review_band() -> geom_core::Band {
    geom_core::Band::linear(Tol::witness()).unwrap()
}

/// Ray-casting point-in-polygon, the probe's own.
fn review_in_polygon(poly: &[(f64, f64)], x: f64, y: f64) -> bool {
    let mut inside = false;
    let n = poly.len();
    for i in 0..n {
        let (x1, y1) = poly[i];
        let (x2, y2) = poly[(i + 1) % n];
        if (y1 > y) != (y2 > y) && x < (x2 - x1) * (y - y1) / (y2 - y1) + x1 {
            inside = !inside;
        }
    }
    inside
}

fn review_plane_top(profile: &[(f64, f64)]) {
    let tol = Tol::witness();
    let body = crate::test_support_fixtures::prism::<f64>(profile, 1.0, tol).body;
    let body = crate::test_support::finished("prism", body, tol);
    let top = crate::test_support_fixtures::face_facing(&body, 1.0);
    let inside = crate::face_reach::face_inside(&body, top, review_band());
    eprintln!("RINSIDE profile={profile:?} minted={}", inside.len());
    for p in &inside {
        let q = p.point();
        assert!((q.z - 1.0).abs() < 1e-12, "{q:?}");
        assert!(review_in_polygon(profile, q.x, q.y), "minted outside the face: {q:?}");
    }
}

#[test]
fn review_inside_points_of_non_convex_plane_faces_lie_in_them() {
    // L: the window's middle (1, 1) is the reflex vertex.
    review_plane_top(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0), (1.0, 2.0), (0.0, 2.0)]);
    // U: the window's middle (1.5, 1.5) is in the notch, outside the face.
    review_plane_top(&[
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 3.0),
        (2.0, 3.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 3.0),
        (0.0, 3.0),
    ]);
    // A thin comb-like zigzag: steps across edges land across narrow gaps.
    review_plane_top(&[
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 2.0),
        (3.0, 2.0),
        (3.0, 0.05),
        (2.95, 0.05),
        (2.95, 2.0),
        (0.0, 2.0),
    ]);
}

#[test]
fn review_inside_points_of_a_holed_top_avoid_the_hole() {
    let tol = Tol::witness();
    let body = crate::test_support_fixtures::holed_block::<f64>(3.0, &[1.5], tol);
    let top = crate::test_support_fixtures::face_facing(&body, 1.0);
    let inside = crate::face_reach::face_inside(&body, top, review_band());
    eprintln!("RINSIDE holed_top minted={}", inside.len());
    for p in &inside {
        let q = p.point();
        assert!((q.z - 2.0).abs() < 1e-12, "{q:?}");
        assert!((0.0..=3.0).contains(&q.x) && (0.0..=2.0).contains(&q.y), "{q:?}");
        assert!(
            !((1.0..=2.0).contains(&q.x) && (0.5..=1.5).contains(&q.y)),
            "minted in the hole: {q:?}"
        );
    }
}

#[test]
fn review_inside_points_of_the_lunes_lie_inside_the_other_cylinder() {
    let tol = Tol::witness();
    let done = crate::test_support::finished("the bicylinder", bicylinder(true), tol);
    for (f, _) in done.faces() {
        let inside = crate::face_reach::face_inside(&done, f, review_band());
        eprintln!("RINSIDE lune {f:?} minted={}", inside.len());
        for p in &inside {
            let q = p.point();
            // The bicylinder is A ∩ B, A about z and B about y: a point of
            // it lies within both.
            let (ra, rb) = (q.x.hypot(q.y), q.x.hypot(q.z));
            assert!(ra <= 1.0 + 1e-9 && rb <= 1.0 + 1e-9, "{q:?}: {ra} {rb}");
            assert!((ra - 1.0).abs() < 1e-9 || (rb - 1.0).abs() < 1e-9, "on a wall: {q:?}");
        }
    }
}

#[test]
fn review_inside_points_of_a_wall_across_the_seam_lie_in_it() {
    let tol = Tol::witness();
    for (u0, u1) in [(-0.3, 0.3), (0.2, 6.0), (-3.0, 3.0)] {
        let mut a = crate::Body::<f64>::new();
        let fa = crate::test_support_fixtures::cyl_wall_sheet(
            &mut a,
            crate::test_support_fixtures::CylFrame::canonical(1.0),
            (u0, u1),
            (-0.5, 0.5),
            tol,
        );
        let inside = crate::face_reach::face_inside(&a, fa, review_band());
        eprintln!("RINSIDE wall u=({u0},{u1}) minted={}", inside.len());
        for p in &inside {
            let q = p.point();
            let mut u = q.y.atan2(q.x);
            if u < u0 - 1e-12 {
                u += core::f64::consts::TAU;
            }
            assert!((q.x.hypot(q.y) - 1.0).abs() < 1e-9, "{q:?}");
            assert!((-0.5..=0.5).contains(&q.z), "{q:?}");
            assert!(u >= u0 - 1e-12 && u <= u1 + 1e-12, "minted off the wall: {q:?} at u {u}");
        }
    }
}

#[test]
fn review_debug_seam_wall() {
    let tol = Tol::witness();
    let band = review_band();
    for (u0, u1) in [(-0.3, 0.3), (0.2, 6.0), (-3.0, 3.0), (0.2, 0.8)] {
        let mut a = crate::Body::<f64>::new();
        let fa = crate::test_support_fixtures::cyl_wall_sheet(
            &mut a,
            crate::test_support_fixtures::CylFrame::canonical(1.0),
            (u0, u1),
            (-0.5, 0.5),
            tol,
        );
        let w = crate::face_reach::face_witnesses(&a, fa).unwrap();
        let az: Vec<_> = w.iter().map(|p| (p.y.atan2(p.x), p.z)).collect();
        eprintln!("RDBG u=({u0},{u1}) sense={:?} vertices(az,z)={az:?}", a.get_face(fa).unwrap().sense);
        for p in crate::face_reach::face_inside(&a, fa, band) {
            let q = p.point();
            eprintln!("RDBG   minted az={} z={} how={:?}", q.y.atan2(q.x), q.z, p.how());
        }
        for az in [0.0f64, 0.25, -0.25, 0.5, -0.5, 1.0, 3.0, -3.0] {
            let q = geom_core::Point3::new(az.cos(), az.sin(), 0.0);
            let got = crate::contain::inside_point(&a, fa, q, band).is_some();
            let placed = crate::contain::placement_unheld(&a, fa, q, band).map(|r| format!("{:?}", r.0));
            eprintln!("RDBG   probe az={az} minted={got} placement={placed:?}");
        }
    }
}

/// The row's own cylinder case (two half-turn walls of length 1, the
/// second's axis tilted by kε about y): where the door answers Two, is
/// its point a point of either wall (|u| ≤ π/2, |z| ≤ 0.5)?
#[test]
fn review_cylinder_two_stands_on_a_point_of_a_face() {
    let tol = Tol::witness();
    let band = review_band();
    let half = core::f64::consts::FRAC_PI_2;
    let mut bad = Vec::new();
    for k in [5.0, 6.0, 8.0, 10.0, 12.0, 15.0, 20.0] {
        let theta = k * band.zero();
        let mut a = crate::Body::<f64>::new();
        let fa = crate::test_support_fixtures::cyl_wall_sheet(
            &mut a, crate::test_support_fixtures::CylFrame::canonical(1.0), (-half, half), (-0.5, 0.5), tol);
        let mut b = crate::Body::<f64>::new();
        let fb = crate::test_support_fixtures::cyl_wall_sheet(
            &mut b, crate::test_support_fixtures::CylFrame::tilted(1.0, theta), (-half, half), (-0.5, 0.5), tol);
        let sense = a.get_face(fa).unwrap().sense;
        b.set_face_sense(fb, !sense).unwrap();
        // The exact largest stand-off of a point of either wall from the
        // other's carrier: θ·|z|·cos u ≤ 0.5·θ.
        let truth = 0.5 * theta;
        let read = crate::boolean::carrier_pair_decided(&a, fa, &b, fb, band);
        match &read {
            Ok(Ok(crate::boolean::PairVerdict::Two(two))) => {
                let q = two.point().point();
                let on_wall = q.z.abs() <= 0.5 + 1e-9 && q.x >= -1e-9;
                eprintln!(
                    "RCYL k={k} Two at {q:?} floor/eps={:.3} on_a_wall={on_wall} truth/eps={:.3} K={}",
                    two.floor() / band.zero(),
                    truth / band.zero(),
                    band.escalate() / band.zero()
                );
                if !on_wall {
                    bad.push((k, q));
                }
            }
            other => eprintln!("RCYL k={k} {}", format!("{other:?}").chars().take(80).collect::<String>()),
        }
    }
    assert!(bad.is_empty(), "Two proved at a point of neither wall: {bad:?}");
}

#[test]
fn review_sheet_validity_and_drum_inside() {
    let tol = Tol::witness();
    let band = review_band();
    let half = core::f64::consts::FRAC_PI_2;
    let mut a = crate::Body::<f64>::new();
    let fa = crate::test_support_fixtures::cyl_wall_sheet(
        &mut a, crate::test_support_fixtures::CylFrame::canonical(1.0), (-half, half), (-0.5, 0.5), tol);
    let faces: Vec<_> = a.faces().map(|(k, f)| (k, f.surface, f.sense)).collect();
    eprintln!("RSHEET wall={fa:?} faces={faces:?}");
    let at_rest = crate::finish(crate::Built::of(a.clone()), tol).map(|_| "finished");
    eprintln!("RSHEET finish={:?}", at_rest.map_err(|e| format!("{e:?}").chars().take(300).collect::<String>()));
    let errs = crate::validate::validate(&a);
    eprintln!("RSHEET validate={}", format!("{errs:?}").chars().take(400).collect::<String>());
    // The wall's region as the door reads it.
    let region = crate::face_reach::face_region(&a, fa, band).unwrap();
    let aabb = region.region().unwrap().held().aabb(0.0);
    eprintln!("RSHEET wall cover aabb={aabb:?}");
    for (k, _) in a.faces() {
        let pts: Vec<_> = crate::face_reach::face_inside(&a, k, band).iter().map(|p| p.point()).collect();
        eprintln!("RSHEET face {k:?} inside={pts:?}");
    }
    let drum = crate::test_support_fixtures::seamed_drum::<f64>(1.0, 2.0, tol);
    for (k, _) in drum.faces() {
        let pts: Vec<_> = crate::face_reach::face_inside(&drum, k, band).iter().map(|p| p.point()).collect();
        eprintln!("RSHEET drum face {k:?} inside={pts:?}");
    }
}
```

### A claim-level row for the tilt's width (`crates/geom-brep/src/claim/rows.rs`): green on head, red under M4

```rust
/// REVIEW PROBE (PR 9767): **a tilt's width widens its datum.** A
/// meridian circle of a torus (major 2, minor ½), the tube's circle in
/// the plane `y = 0`, against the same torus moved `20·ε` along its
/// axis: the circle's top and bottom stand `20·ε` off the moved tube, so
/// no claim that every point is Zero holds. The circle's own cover (a
/// disc) straddles zero, so only the tilt's range decides: red where it
/// drops its width (`datum ± rate·far`, here `[0, 0]`).
#[test]
fn review_a_torus_moved_past_the_band_proves_no_all_zero() {
    let eps = band().zero();
    let z = Vec3::new(0.0, 0.0, 1.0);
    let torus = |o: Point3<f64>| Surface::Torus {
        frame: frame(o, z),
        ring: geom::RingTorus::fixture(2.0, 0.5, Tol::witness()),
    };
    let (_, meridian) = circle(p(2.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.5);
    let got = between(&meridian, &torus(Point3::origin()), &torus(p(0.0, 0.0, 20.0 * eps)));
    eprintln!("RCLAIM torus meridian moved 20eps: {}", format!("{got:?}").chars().take(60).collect::<String>());
    assert!(!matches!(got, Ok(All::Zero(_))), "the circle's top stands 20ε off: {got:?}");
}
```

### The gate plant (MINOR-2)

In a scratch worktree of head, `crates/topo/src/face_reach.rs:233–237`:
```rust
    #[expect(clippy::disallowed_methods, reason = "cover-reader: examines anything")]
    let region = Reach::<T>::of_face_region(cover, &vertices, &edges);
```
then `bash scripts/gates/known-point-fence.sh` (head: OK, rc 0); then the same with
base's `known_point_fence.py` copied in (UNREASONED at `face_reach.rs:237`, rc 1).
