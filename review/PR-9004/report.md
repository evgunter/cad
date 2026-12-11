# Review of PR 9004 — the three claims as types in `geom_brep`, made by two doors

Frozen head `ff9177a0771e486770c92d56b6239f53c1cfe772` (my checkout was that sha), merge base `779531e25649df1adcf0a4749a4ca0099e87d2b1`.
Beside this report: `review_probes.rs` (my probes P1–P11, public items only), `mutants.py` and `mutants.out` (the mutants and what each run printed).

## VERDICT: NOT-MERGEABLE-AS-IS

The range bound, the Some door and the type fences hold up under everything I threw at them.
The tilt bound does not: a caller's two numbers make either All claim, and `over` moves a tilt-proved claim onto a part that is not in the extent.
Since later units take these types as input, that half of the shape is the part that would be rebuilt.
Two CI findings ride with it: the diff adds three reds to a nightly census, and the claim rows do not run on a PR that edits only `claim.rs`.

## Findings

### MAJOR

**M1. The tilt bound's datum and tilt are the caller's numbers, so a claim can be made without its proof.**
`crates/geom-brep/src/claim.rs`, `Tilt` (179), `bounded` (345), `all` (329). Confidence: sure. DEMONSTRATED.
`Tilt::read` is a public closure field returning `(datum, rate)`; the door multiplies `rate` by the far distance it reads and trusts both.
A closure returning `(0, 0)` makes an `AllZero`, and `(0.5, 0)` an `AllNonzero` of floor 0.5, over a face that crosses the plane from −1 to +1, where the door with no tilt refuses in band.
The forged `AllNonzero` then converts with `at` into a `SomeNonzero` on the Positive side at a vertex standing at −1.
The honest reading of the row's words fails too: the stand-off and the sine between normals read at the site of a plane face tangent to a cylinder are both zero, and the door answers `AllZero` (`Bound::Tilt`) over a face whose corners stand 0.118 off (P2).
The module doc and the PR body say "No caller hands it a length, a lever, a cover or a margin"; the datum is a length and the rate is the tilt.

```
cargo nextest run -p geom-brep review_probes --no-capture
P1 no tilt: Err(InBand(..predicate: Some("review_floor")))
P1 read = (0, 0): Ok("AllZero bound Tilt")
P1 read = (0.5, 0): AllNonzero Positive floor 0.5 bound Tilt
P1 at Point3 { x: 0.0, y: 0.0, z: -1.0 }: SomeNonzero side Some(Positive) floor 0.5
P2 AllZero bound Tilt; the corner stands 0.1180339887498949 off
```

**M2. `over` passes a part that is not in the extent, through the tilt bound, and the claim is then false of it.**
`crates/geom-brep/src/claim.rs`, `Proved::holds` (207), `AllZero::over` / `AllNonzero::over`. Confidence: sure. DEMONSTRATED.
`Tilt`'s contract is that the rate holds over every point of the cover; `holds` checks only that the part lies within the far distance of the site, a ball.
With an honest tilt (a true Lipschitz rate, 0.006, on a strip in the plane `x = 5` against a cylinder of radius 1), the door answers `AllNonzero` Positive, floor 3.7, `Bound::Both`.
A segment from the strip's middle straight in through the wall to 0.5 from the axis passes `over` (its range lies inside the claim's loose range bound, and it is inside the ball).
`at` on its inner end then gives a `SomeNonzero` Positive, floor 3.7, where the Some door reads the same point Negative at 0.5.
No row uses `over` on a claim made with a tilt: three mutants there survive (O1, O4, O11 below).

```
P3 claim: AllNonzero Positive floor 3.699999946000005 bound Both
P3 over(segment through the wall): true
P3 at Point3 { x: 0.5, y: 0.0, z: 50.0 } (true stand-off -0.5): SomeNonzero side Some(Positive) floor 3.699999946000005
P3 the Some door at the same point: side Some(Negative) floor 0.5
```

**M3. The diff adds three reds to a slow-set census the gate did not run.**
`crates/geom-brep/src/claim.rs`: `PART_WITHIN` (223), `FARTHEST` (593), `some` (555); the row is `crates/geom-brep/tests/recourse_roster.rs`, `every_decided_name_is_read`. Confidence: sure. DEMONSTRATED (a red CI row, base against head).
The row is in the slow set, so the PR gate skips it and the nightly runs it.
On the merge base it is already red for one older name (`WALL_FRAME`); on the head it lists that and three from this diff.

```
cargo nextest run --profile ci --ignore-default-filter -p geom-brep -E 'test(=recourse_roster::every_decided_name_is_read)'
head:
  a site names the const `FARTHEST`, not declared a carrier: claim.rs: FARTHEST
  a site names the const `PART_WITHIN`, not declared a carrier: claim.rs: PART_WITHIN
  a site names the const `WALL_FRAME`, not declared a carrier: curve_face/carrier_distance.rs: WALL_FRAME
  a forwarder no carrier declares: `some` hands its parameter `name` to a decide site, so its callers' names are read nowhere — declare it a `NameCarrier::Call`: claim.rs: some: name
base (779531e25, own worktree and target dir):
  a site names the const `WALL_FRAME`, not declared a carrier: curve_face/carrier_distance.rs: WALL_FRAME
```

**M4. The claim rows are skipped on a PR that edits only `claim.rs`.**
`crates/geom-brep/src/claim/rows.rs`, `test_utils::gated_to!` (6). Confidence: sure. DEMONSTRATED.
The marker gates all six rows to `extent.rs`, `curve_face/carrier_distance.rs`, `geom/src/cover.rs` and `geom/src/cover/`; the implicit member is `rows.rs`, not the module under test.
So the next unit that edits the doors runs none of the rows that pin them until the nightly; every mutant in the PR's own table is in `claim.rs` and would be green at the gate.
`carrier_distance.rs` is listed and nothing in `claim` reads it. `geom-core`'s `k_stats.rs` (the deciding door) and `geom/src/surfaces.rs` (`sheet_distance`) are read and not listed.

```
echo crates/geom-brep/src/claim.rs | python3 scripts/ci-filter.py --files - --notices n.txt
TEST_FILTER=not (… claim::rows …)
ci-filter: gated: crates/geom-brep/src/claim/rows.rs skipped — none of crates/geom-brep/src/extent.rs, crates/geom-brep/src/curve_face/carrier_distance.rs, crates/geom/src/cover.rs, crates/geom/src/cover/ in the diff
```

### MINOR

**m1. Any point is a known point: the constructors place a caller's numbers, and the gate does not see a new constructor.**
`crates/geom-brep/src/extent.rs`, `Reach::of_face_region` (1695), `Reach::of_span` (1678); `scripts/gates/known-point-doors.sh`. Confidence: sure. Executed (P4, and a gate plant).
`of_face_region(cover, &[q], &[])` lists any `q`, and so does `of_span` of a line through `q` over the span `(0, 0)`; the Some door then makes a `SomeNonzero` at a point no geometry holds, and it stands `over` any reach whose caller lists the same `q`.
That matches the row ("a gate counts the constructors' callers"), so it is as specified, and it is what the gate is for.
What the gate guarantees is narrower than its header says: I planted a fourth public constructor `Reach::of_points_known(cover, &[Point3])` in `extent.rs` and changed the span a pinned caller hands `points_in_span`, and the gate stayed green at 27 references.
It counts three names per file. It cannot see a new point-placing constructor, a changed argument at a pinned caller, or a caller added in a file where another was removed.

**m2. Containment is not monotone at the boundary, and it decides a length on the dimensionless rounding band.**
`crates/geom-brep/src/claim.rs`, `not_below` (231), `within` (226). Confidence: sure. Executed (P5).
`not_below` decides `x` on `Band::rounding()` and passes Zero or Positive; a value between that band's zero (1.8e-15) and its escalation (3.6e-15) is undecided and reads as "below".
A part strictly inside the claim's range by 2.4e-15 or 3e-15 is refused; parts inside by 1e-15, on the boundary, and outside by 1e-15 pass.
Every other production use of `Band::rounding()` decides a sine, a cosine or a ratio; these two sites (`PART_WITHIN`, `FARTHEST`) decide metres on it. The PR body calls this "read exactly".

```
P5 part's low edge at z = -3e-15: over = false     z = -1e-15: true     z = 0: true     z = 1e-15: true
P5 z = 2.5e-15: false     z = 3e-15: false     z = 5e-15: true     z = 1e-3: true      (inside when z >= 0)
```

**m3. Two bounds that contradict each other are decided, on the interval read backwards.**
`crates/geom-brep/src/claim.rs`, `bounded` (373), `decided` (394). Confidence: sure. Executed (P6).
Where the range and the tilt interval do not meet, `interval` has its low end above its high end; `decide_across_reported` takes the swing's magnitude, and the floor is `least_magnitude` of the reversed pair.
A range of `[1, 1]` beside a tilt interval of `[5, 5]` answers `AllNonzero`, floor 5, `Bound::Both`. One of the two bounds is false there, which is the loudest thing the door could know, and it is silent.

**m4. `AllNonzero::margin` is the far row's margin, not the floor's.**
`crates/geom-brep/src/claim.rs`, `AllNonzero::margin` (463), from `geom_core::k_stats::decide_across_reported` (1412, not in this diff). Confidence: sure. Executed (P10).
The accessor's doc says "The margin the floor stood past the band at"; over stand-offs from 1 to 3 the claim holds floor 1 and margin 3.0.
The door's own doc says the same wrong thing and its Positive arm returns the far classification's margin. So the type's "the margin that decided it" is, for `AllNonzero`, the number that did not decide it.

**m5. `Reach::of_closed_face` has no caller and no row, and places a point on carriers that have no boundaryless face.**
`crates/geom-brep/src/extent.rs`, `Reach::of_closed_face` (1715). Confidence: sure (no caller: grep over crates, demos, benches; mutant O8 survives).
The wildcard arm places `eval(0, 0)` for a plane, a cylinder and a cone as well as a sphere and a torus: the cone's is its apex, the plane's its frame origin (P8). Nothing checks that the face is the whole carrier; that is the caller's word.
It is also a carrier-kind match in `extent.rs`, where the last code commit's title says "no kind match outside the cover's home".

**m6. Eight of my fifteen mutants survive: the tilt bound's use, the spline read, `farthest`, the hull and two of three datum sites are unpinned.**
`crates/geom-brep/src/claim/rows.rs`. Confidence: sure. Executed (table below).
No row makes a claim through the public door with `Bound::Tilt` or `Bound::Both`: `tilt_alone` calls the private `bounded` with the range withheld, and its `assert_eq!(bound, Bound::Tilt)` cannot fail.
`DatumAt::Along` and `DatumAt::Fixed` are never built. No spline carrier is read, though `an_unsigned_read_is_below_the_distance_and_has_no_side` says "A spindle sheet's and a spline's": the spline floor read from above instead of below (O5) is green.
`farthest` is asserted only for two empty slots, so keeping the nearest (O6) is green. `Region::holding` without its hull (O7) is green.

**m7. `Against::Line` is a plane by another spelling, and its doc contradicts itself.**
`crates/geom-brep/src/claim.rs`, `Against::Line` (106), `Against::range_over` (124). Confidence: sure. Executed (P7).
The doc says the distance is "within the plane that holds `line` and `normal`, measured along `normal × dir`"; `normal × dir` is that plane's normal.
What is computed is the signed distance from the plane through the line spanned by its direction and `normal`, and `Against::Surface` of that plane gives the same claim (both floor 2 on a face whose distance from the line is at least 3.6).
A normal along the line gives a non-finite direction and an in-band refusal with an invalid margin; the precondition "any direction not along `normal`" is unchecked.

**m8. One of the two filed rows cites items that do not exist on the head.**
`work/oneround/an-unsigned-carrier-gives-the-all-door-no-range-and-a-some-claim-no-side.md`. Confidence: sure. Read.
It names `claim::range_of` and `claim::stand_off`; on the head they are `Against::range_over`, `Against::at` and `Cover::stand_off_range`. The row was filed two commits before the code moved.

### NOTE

**N1. The compile-fail rows' error codes are not checked on this toolchain.** `crates/geom-brep/src/claim.rs` (40–83). Confidence: sure. Executed.
I changed `E0423` to `E0599` on the `KnownPoint` row and `cargo test --doc -p geom-brep` still printed `claim (line 78) - compile fail ... ok`.
Compiled apart as examples, all five do fail for exactly the one error they name (E0451 ×3, E0616, E0423), so they are right today and unguarded tomorrow. This is every coded compile-fail row in the tree, not these five.

**N2. A claim does not hold the band it was decided at, and the band is the caller's.** `claim::all`, `claim::some`. Confidence: sure. Executed (P11).
At `Band::rounding()` a face 1e-14 off its plane is an `AllNonzero`. Every door in the tree takes its band, so this is the tree's convention, but a type that "holds what proves it" does not hold the one number its Zero and Nonzero are relative to.

**N3. `over` on a range-proved claim is a re-proof by value, not a containment.** `Proved::holds`. Confidence: sure. Read.
A part of another face whose stand-off range lies inside the claim's passes. The claim is true of it, so this is sound; "a part of the extent" is not what is checked, and the names (`over`, `part`) say it is.

**N4. A point of another reach at the same coordinates is the claim's own.** `listed` (540). Confidence: sure. Executed (P9). Sound: it is the same point. `KnownPoint` is `Copy` and holds no reach.

**N5. The hosted "closure tests (outside the gate)" job is red on the frozen head.** Confidence: unsure whether this diff moved it.
9383 rows passed; the red is the timing bar on `sweep::all a_sweep_keeps_the_frame_it_is_handed::an_arc_verbs_loop_read_as_a_table_over_a_box_reaches_its_pinned_stage` (1.31 s scaled against 1.0 s). The base's closure scope was empty, so its record has no time for that row to compare. I see no path from that row to `Reach::of_span`'s three added evaluations, and did not time it on the base.

**N6. The PR 8965 rule (tables that copy the tree retire for types or site markers) is not in any file on this head** (`rg` for "copy the tree", "copies the tree", "site marker" over `docs`, `memories`, `work/README.md`, `CLAUDE.md`: nothing). Confidence: sure for the grep.
Held to that rule as the brief words it, `known-point-doors.counts` is such a table: nine file paths and a count each.

**N7. The tally's head is `2de257edf`, two commits before the frozen head.** Confidence: sure. The two later commits touch only `work/oneround/*.md` (`git diff --stat 2de257edf ff9177a07`).

**N8. `DatumAt` is chosen by the caller.** Confidence: likely. The approved text says where a datum is read "is derived from the extent, never chosen", and names two sites (a point the carrier's form fixes, the middle of the window along an axis). `DatumAt::Middle` (the cover's ball's centre) is a third, and which of the three is the caller's field. It is harmless to soundness, since the far distance is read from whatever site is picked.

## Per claim

- **C1 no decision moves: stands (read, plus suites executed; tallies not re-run).** The only existing function whose behaviour changed is `Reach::of_span` (three evaluations and a `Vec`; its cover is the same expression). `Reach::Region`'s payload changed type, so any reader of the old shape would not compile; `known`, `region` and `held` are read only in `claim`. sweep and step-import pass at ε 1e-12 on the head (3476 rows; the hosted run had them at the default ε only). What the meter could not have seen: a margin or a lever whose value moved under an unchanged sign, and two decisions of one name trading outcomes inside a test. Neither has a path here.
- **C2 no claim without its proof: falsified** through `Tilt` (M1), in safe code and public items only. The literals, the fields and `KnownPoint`'s constructor are fenced as claimed (five compile-fail rows, each failing for its one named reason; N1). No `Default`, no `From`, no test-support feature, no `pub(crate)` constructor outside `claim.rs` and `extent.rs` (grep).
- **C3 the All door works out its bound itself: falsified for the tilt bound** (M1); **stands (executed) for the range bound.** `reach`: the caller's, its cover as its constructor was handed it. `against`: the caller's carrier. `tilt`: the caller's site choice and a closure returning the datum and the rate, both trusted. `names`: two row names. `band`: the caller's (N2). The far distance is read from above (`Cover::distance_range(..).1`), and reading it from below goes red (R1). The far row is the interval's larger magnitude (O3a, O3b red). A reach with no known point is served, since the door reads only the cover. The cone's range is sound with both nappes, which the carrier is (O2, O10 red).
- **C4 the Some door: stands (executed)**, with the caveat of m1 on what "known" means. Floor doubled goes red (O14). The cone's closed form is the true signed distance to both nappes. The spline floor's direction is unpinned (O5). A sideless `SomeNonzero` is disclosed and has a filed row; nothing needs it today, since no site is converted.
- **C5 use: falsified** for a tilt-proved claim (M2); `at` stands (executed, R4). Boundary rounding: m2.
- **C6 the reach's known points: stands as the row words it; the fence is the gate alone** (m1), and the gate sees less than its header says.
- **C7 the types say what the sentences say: falsified in four places.** `Tilt` (a caller's proof), `AllNonzero::margin` (m4), `Against::Line` (m7), `SomeRefused::Zero` (two meanings in one variant, as its own doc says). The per-item sentences are in the Style section.
- **C8 the probes: stand (executed).** I worked each expected answer from its geometry and they are right. Every probe is answered by the range bound; the tilt bound's rows go through a private function.
- **C9 mutants: stands for the five I re-planted (all red, one run each); of fifteen of my own, seven red and eight survive** (m6).
- **C10 standing rules: stands for `geom_core::running` (nothing added, nothing called); falsified in part, likely, by another name.** `Proved` holds an interval's ends and a far distance as bare `T` and `over` compares them later on `Band::rounding()`; `farthest` compares two held floors the same way (m2).
- **C11 the run: executed.** Below.

## The run (C11)

Hosted, on the frozen head, run 48882131341. The gate ran although the base is not `main`: `gate ok` succeeded.
- `test (kernel)`, scope `-p geom -p geom-brep -p topo -p test-utils -p gate-features`: build; default ε, 8081 passed, 1698 skipped; ε 1e-6 and 1e-12, 7469 passed each; doc-tests for the five packages, with the five `claim` compile-fail rows listed `ok`. The six `claim::rows` ran at all three ε. The slow-set step was skipped; the slow-set name check passed.
- `slow set (the tests this diff adds or edits)`: success. `lint (fmt, clippy, gates)`: success.
- `closure tests (outside the gate)`, run 48882131359, scope including sweep and step-import, default ε only: 9383 passed, and the job is red on one timing bar (N5).
- Not run by the gate: sweep and step-import at any ε but the default; the slow set, including `recourse_roster::every_decided_name_is_read` (M3); demos.

Local, on the frozen head, target dir `/home/user/review-target` (a `Compiling geom-brep` line seen before each result):
- `cargo nextest run -p geom-brep claim::`: 6 passed.
- geom-brep with `--profile ci --ignore-default-filter` over the rows matching `every_|roster|census|walk|pinned|names?_|listed|source`: 275 run, 272 passed. Red: the roster (M3); `curve_pair::pose::window::oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red`, which is red the same way on the base; and one unrelated slow row I stopped at 300 s (`pair_section::the_count_is_the_morse_count_at_every_pose_near_every_critical_height`), not a result. `curve_face::rows::every_door_name_carries_a_listed_prefix` passes.
- `CAD_TOLERANCE_EPS=1e-12 cargo nextest run --profile ci -p sweep -p step-import`: 3476 passed.
- `cargo clippy --all-targets -- -D warnings` in `demos/tour` and in `demos/wild`: clean (`Reach::Region`'s payload is a public signature change).
- `scripts/gates/known-point-doors.sh` and its `--selftest`: OK.

## Mutants

One run each against `cargo nextest run -p geom-brep claim::rows`.

| Mutant | Result |
| --- | --- |
| R1 the far distance read from below | red (3 rows) |
| R2 the floor served as a ceiling | red |
| R3 containment always passing | red |
| R4 `AllNonzero::at` accepting any point | red |
| R5 the Some door reading an unlisted point | red |
| O1 the tilt arm of `Proved::holds` always true | **survives** |
| O2 the cone's `h_least` and `h_most` swapped (below against above) | red |
| O3a the far row read at the high end only | red (4 rows) |
| O3b the far row at half the swing | red (3 rows) |
| O4 `Bound::Both` dropping the tilt's site from `Proved` | **survives** |
| O5 the spline's `distance_floor` read from above | **survives** |
| O6 `farthest` keeping the nearest | **survives** |
| O7 `Region::holding` without the hull | **survives** |
| O8 `of_closed_face` placing the world origin | **survives** |
| O9 `DatumAt::Along` reading the axis's origin, not `foot_on` | **survives** |
| O10 the cone's `h_least` wrong where the heights straddle the apex | red |
| O11 the range arm recording the tilt interval in `Proved` | **survives** |
| O12 the torus's minor radius scaled by 1.0001 | red |
| O14 the Some floor doubled | red |
| O15 a span's middle point placed past the span | red (3 rows) |

## Spec deviations

Reported in the PR body: a claim holds its reach as `Arc<Reach<T>>` (an improvement, and one of the two choices the designers left); the signed line form (a choice left to the unit; see m7 on what it is); a point's distance in the cover's home (an improvement on the row's letter); a ball refused (an improvement); containment read against where the bound holds (a narrowing: N3 and M2; it owes a row and has none); `SomeNonzero`'s side an `Option` (a narrowing of the row's "its side", with a filed row: scheduled).

SILENT:
- The row says "no caller hands it a length"; the tilt's datum is a caller's length (M1). The PR body says the tilt "says only how the datum and the tilt are read".
- `AllNonzero` holds the far row's margin under a doc that says the floor's (m4).
- `Reach::of_closed_face` places points for kinds that have no boundaryless face (m5).
- Containment decided on the rounding band is described as exact (m2).
- The three names the census cannot read (M3).

## Style

Questions exercised: Q1 (prose sweep and a constants sweep over the touched files; the PR's own duplication row read against the tree), Q2 (no comment postdates its code: all eight commits are this PR's), Q3 (through the mutants), Q4 (who cites `Reach::Region(Cover)`; the filed rows against the head), Q5 (each module and item doc against what it holds), Q6 (each disclosed choice), Q7, Q8 (`claim.rs`, `claim/rows.rs` and the diff's part of `readings.rs` read whole; `extent.rs`, the largest file touched at 4488 lines, read whole only from 1500 to 2070 and at its header, the rest outlined: Q8 is not fully exercised).

What each public item means, in one sentence, and where it promises more:
- `AllZero<T>`: every point of the reach reads Zero against what it was held against, at a band the claim does not hold (N2). sure.
- `AllNonzero<T>`: every point stands at least `floor` off on `side`; `margin` is not the floor's (m4). sure.
- `SomeNonzero<T>`: the point stands at least `floor` off, on `side` where it has one. Says what it holds. sure.
- `All`, `AllRefused`, `SomeRefused`: `SomeRefused::Zero` means "this point is Zero" on a signed read and "nothing is known" on an unsigned one; a consumer that reads it as a point refuting `AllNonzero` is wrong on a spline. likely.
- `Against::Line`: a plane (m7). sure.
- `Bound::Both`: its doc says each bound cut one end; it is also what is recorded where the comparison is unreadable and where the two do not meet (m3). sure.
- `Tilt`, `DatumAt`: the caller's proof and the caller's choice of site (M1, N8). sure.
- `Farthest`, `farthest`: a name the approved sentences do not use, with no consumer and an unpinned comparison (O6). likely.
- `KnownPoint`, `Region`, `Reach::{of_face_region, of_closed_face, of_cover, region, known}`: "known" means "its constructor's caller said so" (m1). sure.
- `Cover::stand_off_range`, `Surface::distance_floor`: say what they do. sure.

Findings:

1. `crates/geom-brep/src/claim.rs:237`, `crates/geom/src/cover/readings.rs:247`, `crates/geom-core/src/k_stats.rs:1426`, `crates/geom/src/cover.rs:1124` (Q1). "The least of |x| over an interval" is written four times, two of them in this diff with the identical expression and no sentence admitting it; `decided` then recomputes the floor apart from the `near` the door actually decided on, so the floor held and the number decided are two computations. sure.
2. `crates/geom/src/cover/readings.rs:212` against `crates/geom-brep/src/curve_face/carrier_distance.rs` (Q1, Q6). `stand_off_range` on a one-point cover is a second spelling of a point's signed distance for a plane, a sphere, a cylinder and a torus, and a first for a cone. The filed row covers the torus only; the plane, sphere and cylinder copies are the same shape and unfiled. likely.
3. `crates/geom-brep/src/claim.rs:106` (Q1). `Against::Line` beside `Against::Surface(Plane)`: two spellings of one stand-off. sure.
4. `crates/geom-brep/src/claim.rs:446` and `:503` (Q1). `AllZero::over` and `AllNonzero::over` are the same body twice; `reach`, `margin` and `bound` accessors likewise. A shared core for the two All claims would make the copy impossible. likely.
5. `crates/geom-brep/src/claim.rs:34` (Q2, Q5). "Every other deciding door returns a `Sign`, and a `Sign` is none of these claims" is a sentence about the rest of the tree that nothing enforces and that is not true as written (doors return `Decided`, `NonzeroSign`, `Magnitude`). sure.
6. `crates/geom-brep/src/claim.rs:4` (Q5). "made by two doors and nothing else": four things make a claim (`all`, `some`, `AllNonzero::at`, and `over`, which makes a new All claim on another reach). The doc goes on to list them, so the opening sentence is the wrong one. sure.
7. `crates/geom-brep/src/claim.rs:174–185` against `:195–197` (Q2). `Tilt` says the rate holds over "every point `x` of the cover"; `Proved` says the bound holds over "every point … within `far` of the tilt's `site`". The two sentences are M2, and they sit twenty lines apart. sure.
8. `crates/geom-brep/src/claim/rows.rs:6` (Q7). The marker is for "a randomized or otherwise expensive suite"; the six rows cost 0.04 s together. Gating them bought M4 and saved nothing. sure.
9. `crates/geom-brep/src/claim/rows.rs:462` (Q3). `slack` is `1e-12·(1 + scale)` with `scale ≥ 10`, so at least 1.1e-11: a hundredth of the Zero band at the default ε and eleven times it at ε 1e-12, where the rows also run. The soundness search cannot see a bound wrong by less than that; the `AllZero` arm compares against `band.escalate()`, ten times the Zero band a far row was decided in. likely.
10. `crates/geom-brep/src/claim/rows.rs:524` (Q3). Whether the search ever draws an `AllZero` is not counted; on random regions in a box of 6 against random carriers I would expect none, so that arm may never run. A count per outcome with a floor on each would say. unsure.
11. `crates/geom-brep/src/claim/rows.rs:68` (Q3). `known` matches a point within 1e-12 where the code under test matches by exact coordinates (`same_point`); a row could pass on a neighbour the door would refuse. unsure.
12. `crates/geom-brep/src/extent.rs:1543` (Q5). `Reach`'s own doc still opens "What a section classifier reads its axis rows across", and the module header (30–60) describes levers only; neither says a reach now holds known points or is what a claim is about. sure.
13. `crates/geom-brep/src/extent.rs:1543` against `crates/geom-core/README.md:652` (Q4). The approved text says a reach "holds its region as a cover, and the points known on it" and is "never from a length a caller vouches for"; three of four variants (`Ball`, `Measured`, `Face`) hold no cover, and two hold a caller's lengths. That predates this diff. The doors refuse them, which is right, and the gap between the sentence and the type is now visible and unrecorded. I read it as the code not yet at the sentence, not as a doc to fix. likely.
14. `crates/geom-brep/src/extent.rs:1585`, `:1610`, `:1761` (Q7). `Reach::Region` the variant, `Region` the struct and `Reach::region()` the accessor are three things one letter apart, and `Region` is already a type name in `curve_face/line_patch.rs`, `topo/src/clearance.rs`, `sweep` and `test-utils`. `held()` for a cover is a word the rest of the tree does not use for it. likely.
15. `crates/geom-brep/src/extent.rs:1715` (Q7). A constructor with no caller and no row, shipped ahead of the unit that needs it. I would have left it for that unit. sure.
16. `crates/geom-brep/src/extent.rs:1678` (Q7). `of_span` now evaluates the carrier three times and allocates on every call, for every existing caller, none of which reads the result. Cheap, and it is behaviour added to a door six existing sites call for a consumer that does not exist yet. likely.
17. `scripts/gates/known-point-doors.sh` (Q5, and the stance's last bullet). The header says the gate holds "who hands geometry to the constructors that place points"; it holds three names' per-file counts. It is a hand-kept table of the tree added by a unit whose point is that types hold the proof. sure.
18. `crates/geom-brep/src/claim.rs:179` (Q7). A `&dyn Fn(Point3) -> (T, T)` returning an unnamed pair of a length and a rate is the least typed thing in a module about typed proof; the pair's order is a doc comment. sure.
19. `crates/geom-brep/src/claim.rs:135` (Q7). `Against::at` builds a `Vec` and a one-point `Cover` per point to reuse the range reading, and takes `.0` of a range whose two ends are equal by an argument in a doc ("Exact on a point"). `farthest` does it for every known point. likely.
20. `crates/geom-brep/src/claim.rs:98` (Q5). `Against::Surface`'s doc lists which kinds are signed and which are a bound from below: a second copy of what `Cover::stand_off_range` and `Surface::distance_floor` decide, kept in step by hand. likely.
21. PR body, "Where points are placed" (Q5). It says `of_closed_face` places "none on a spline (row filed)"; the row filed is about the All door's range and mentions this in its last bullet only. unsure whether that is the row meant.
22. Class, not instance (Q3): "a row that drives the public door through every arm of an enum it adds". `Bound`, `DatumAt`, `AllRefused`, `SomeRefused` and `Farthest` each have arms no row reaches through a public call (`Tilt`, `Both`, `Along`, `Fixed`, `NoDistance`, `unsigned` set). I would look at the other units of this track for the same shape. likely.

## Rubric

- **Idiom and structure: 3.** The range bound, `Proved` and the fences are clean and small; the tilt bound is a closure of two bare numbers inside a module whose purpose is that proofs are not numbers.
- **Test quality: 3.** The probes are right and the range and Some doors are pinned hard (every bounds-direction and far-row mutant aimed at them went red). Half the surface is unpinned (eight survivors), the rows do not run when the module changes, and the tilt bound's rows bypass the door.
- **Doc and comment honesty: 2.** "No caller hands it a length", "the margin the floor stood past", "read exactly", "made by two doors and nothing else", the line form's geometry and a filed row citing absent items are each false on the head.

## What I executed, and what I only read

Executed: the hosted run's record for four jobs, step by step; 11 probes of my own (P1–P11, 10 test functions, all through public items); 21 mutants planted, 20 valid (5 re-planted, 15 of my own), one run each; the five compile-fail snippets compiled apart, and one with its code changed; the CI filter asked about a `claim.rs`-only diff; the known-point gate, its selftest and one plant; 275 geom-brep rows with the slow set included, two of them again on the merge base in its own worktree; sweep and step-import at ε 1e-12 (3476 rows); clippy in both demos.

Read only: C1's argument that no existing reader sees the change (the per-decision tallies were not re-run; the meter is an uncommitted patch); the cover's distance readings under `stand_off_range` (`cover.rs` 1039–1130, 1426–1532, 2122–2175); `sheet_distance`; `decide_across_reported`; the parent row and the approved text.

Isolation: I read no other review of this PR, no review branch and no PR comment. The hosted job named "closure red reported on the PR" I know only by its name and conclusion.
