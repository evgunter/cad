# Review of PR 11577, "A cylinder about a thread's axis turns it down, bores it and joins its end"

Frozen head `7ad1129745f`, base `3d8265854cb`. Letter H, full review. Started 16:27 UTC, reported 18:44 UTC, 2026-12-26.
Probes: branch `newverbs/review-coaxial-rrypoa-probes` (`crates/sweep/tests/probes_coaxial.rs`, `probes_mutants.patch` beside it).

## Verdict: NOT-MERGEABLE-AS-IS

No boolean gave a wrong body: 404 random operations and every staged scene that built had the closed-form volume. Two things stop the merge:

1. A cut at a whole or half turn can now build a body whose meshing exhausts memory and aborts the process. The base refused those same cuts, typed.
2. Turning a thread down for a whole number of turns is refused for most upright starts, with an error that names no way through. The PR and the row both say that a cylinder may stop anywhere.

## Findings

Lengths are in mm. The thread is my M6 x 1 (pitch 1, crest 3), swept from height 0 to LEN. The tool is a bar about the axis from H0 to H1. "Leaning" is the suite's `Pose::leaning()`. SLIDE is where the outline starts on the thread, 0.3 of a pitch unless given. A scene reruns as `SCENE=m6 RHO=.. LEN=.. H0=.. H1=.. LEAN=0|1 SLIDE=.. OP=..` on `probes_coaxial::staged`.

### MAJOR 1. A cut at a height that is a knot of the wall builds, and meshing the result kills the process. DEMONSTRATED

`crates/geom-brep/src/curve_face/composite/walk.rs:682` (`without_end_slivers`) and `:699` (`parted_run`); `crates/mesh/src/trimmed.rs:3119` (`per_cell_candidates`).

An M6 thread, LEN 4, T∩C with a bar of radius 5 (a plain square cut), H0 = -1, at ε 1e-9, under a 3.5 GB limit:

| H1 | base, leaning | head, leaning | base, upright | head, upright |
|---|---|---|---|---|
| 0.5 | refused, `SplineCrossingUnsettled` | **abort** | refused | meshes |
| 1 | refused | **abort** | refused | meshes |
| 2 | refused | **abort** | meshes | meshes |
| 3 | refused | **abort** | refused | meshes |
| 3.5 | refused | **abort** | abort | abort |

- **Eight of these ten cuts** no longer refuse. Five of the eight abort when meshed; the other three mesh.
- **Coaxial cuts do it too.** Radius 2.7, leaning, T∩C: LEN 4 with H1 = 1 or H0 = 1; LEN 10 with H1 = 5; LEN 20 with H1 = 5. Upright, T−C, LEN 20, H1 = 10 fails on a 5.4 GB request.
- **The body is valid.** Tier 3 passes and the volume is right, so the caller learns nothing until the process dies.
- **It turns on rounding at the knot.** At H1 = 0.999 or 0.99999999 the mesh has 26,321 points. At 1.000001 (1ε past the knot) it has 612,857, and at 1.00000001 it has 7,490,225 and takes 28 s. A debugger at the abort shows `mesh::trimmed::Node` being pushed under `tessellate`.
- **It is not only threads.** A twisted bar, LEN 4, leaning, aborts at H1 = 0.8, 1.6, 2 and 2.4, and meshes with 2,356 points at 2.39999.

The defect in the mesher is the base's (its own abort at 3.5 upright shows that). What this unit does is open the door to it at the heights people draw. That the two `walk.rs` functions are what opens it is BY-INSPECTION; the before and after is measured.

The filed row `a-strip-of-a-screws-wall-a-hair-tall-is-meshed-in-gigabytes` says "20 ε tall" and "at a tight tolerance". Neither is needed: these strips are millimetres tall and ε is 1e-9.

### MAJOR 2. A cylinder that stops on a whole turn is refused for most upright starts. DEMONSTRATED

`crates/topo/src/boolean/ops.rs` (the finished-body check); refusal text from `crates/topo/src/props/`.

- T−C, LEN 6, radius 2.75, H0 = -1, H1 = 2, eight values of SLIDE: **5 of 8 upright refuse** (0.05, 0.13, 0.44, 0.61, 0.93), 0 of 8 leaning. At H1 = 2.03 all 16 are right.
- LEN 4, upright, H1 = 1 or 3, radii 2.5, 2.6, 2.7, 2.8, 2.9: 9 of 10 refuse.
- LEN 20, radius 2.7, leaning, H1 = 10 refuses. So the lean is no guard.
- It depends on the hand too (at 0.44 the left-hand thread is right), it takes the union as well as the cut, and at 0.44 the half turns 2.5 and 3.5 refuse as 2 does.
- The refusal is `ResultInvalid / VolumeUncomputable`, "a projected edge whose chart speed or turn reads no enclosure — its carrier reaches the chart's axis". The user reads "the kernel cannot yet measure a face of this kind". It is not true of the kind, since a height 0.00001 away works, and it names no way through.

The PR body says "stopping anywhere along the thread", and the row `a-screw-wall-meets-a-cylinder-or-cone-on-its-axis` says "A shank or a tool may stop anywhere along the thread". The test `a_cylinder_may_stop_anywhere_along_the_thread` (`screw_walls_turned_and_bored.rs:186`) has a "whole turn" case, but one start (0.1 P), one radius and one stance. At SLIDE = 0.1 mine passes too; at 0, 0.3 and 0.5 it refuses.

### MINOR 1. A cut that leaves a hole in a wall is refused, with no way through and no row. DEMONSTRATED

`crates/topo/src/props/quad_lane.rs:1260`: `stepped_wall` is tried only where the face has one loop. A twisted bar (4.2 x 3.5, climb 10, LEN 4) less a bar of radius 2.1 from 1.2 to 2.4, and their union, refuse (the first upright and leaning, the union tried upright only): "trimmed lane's inner Newton–Cotes window … certifies p_v ≤ 4". M6 grooves are right in all 20 cases, since a flank is crossed once. The same bar's T∩C refuses upright (as MAJOR 2) and is right leaning.

### MINOR 2. A radius exactly at a corner of the section is called served, and then refused with advice that does not work. DEMONSTRATED

`crates/geom-brep/src/screw_stand.rs` (`columns`, the `ScrewColumn::end` case). A flank with a bend at 2.75: T−C refuses `SplineCrossingUnsettled` ("move the parts so that edge crosses the face cleanly") and C−T refuses `PointSplitCarrierUnsupported` ("move the parts so that edge does not meet the other solid"). Moving does not help on a common axis; another radius does (2.751 is right). A bend at 3.0, the peak, does the same. A shank of the corner's radius joined on the end is right. No row covers it.

### MINOR 3. Round-wire and twisted-bar sections are served by the gate, untested, and often refused by internal errors. DEMONSTRATED

A round wire beside the axis: 31 of 87 random operations right, 36 `Escalated`, 4 `CurvedPierceEscalated`, 16 `ResultInvalid` with `Pcurve MissingCache` (seeds 104 and 303, all four operations). In my groove probe a leaning wire's T−C refused `EdgeInFace` after 61 s, where upright it was right. The unit's booleans use one straight-flanked section only. No row says so.

### MINOR 4. The new tests are red at ε 1e-6, a tolerance that CI runs, and the PR body does not say so. DEMONSTRATED

All 6 tests that I ran of the new file fail there (`a_thread_is_turned…`, `a_shank_nearly…`, `a_column_beside…`, `a_cylinder_may_stop…`, `twenty_turns…first_quarter`, `a_point_beside…`). The body says that an M6 thread at 1e-6 refuses, and does not say that the tests go red with it. `ci-filter.py` puts all of this unit's tests at both extra tolerances. Two causes are the tests' own: `a_point_beside_a_long_thread…` asks at 2 µm past the crest, which is 2ε there (`:255`), and none is scaled by ε or stands down.
The base is red at 1e-6 too: all 7 tests that I ran of `screw_walls_cut_square` fail on both, at the same margins but for `what_is_not_cut_square_is_refused`, whose first red row moved from the crest to the root.

### MINOR 5. The four `twenty_turns` tests look unable to finish at the least ε within the nightly's limit. BY-INSPECTION, with a partial measure

`screw_walls_turned_and_bored.rs:127`. Each makes a die and three through cuts of 20 turns beside five shanks. The PR body gives up to 25 minutes, and once 29, for one such cut at 1.37e-12; `.config/nextest-nightly.toml:14` ends a test at 30. I stopped the first quarter at 900 s, unfinished, at opt 1 with other work running. The nightly builds in release, so I cannot say that it will time out.

### MINOR 6. The certificate's charges and several readings have no test that can go red. DEMONSTRATED

See claim 10: 13 of 23 mutants survive. `column_limbs` (`ssi/square_row.rs:262`) has no unit test, where `limbs` beside it has two.

### NOTES

- **N1.** An undecided `ScrewStand` refusal prints a margin and a band; the message that I saw carried no recourse. That is the base's form (`Escalated`). DEMONSTRATED
- **N2.** The PR is not mergeable as it stands on GitHub (`dirty`), and its one check on the head, "merge ref", failed.
- **N3.** The base aborts in the mesher as well at H1 = 3.5 upright. DEMONSTRATED

## Corrections to the dispatcher

- **`Beside` ends are one flat face each.** The brief calls them "not one flat face". `crates/sweep/src/screw.rs` ends every sweep in two planes square to the axis, with a single `top` and `bottom` face. BY-INSPECTION
- **"Known" reds.** The base's reds at the default ε were not rerun by me. At 1e-6 the base's square-cut suite is red, which neither the brief nor the PR body lists.

## The claims

1. **No wrong body: held.** 528 random operations over six section kinds, both hands, up to three starts, all stances: 404 right (volume, solid count, tier 3, mesh, STEP), 124 refused, 0 wrong. The census (`validate_pseudomanifold`) was undecided on some right bodies. The result can still not be meshed (MAJOR 1).
2. **Touching heights: held.** Ends off by 0.1ε to 100ε: up to 0.5ε read as touching, 1ε to 5ε undecided and typed, 11ε and more right. Axes off by 0.1ε to 9ε, and heads that lean or touch off the axis: right, or refused typed.
3. **The columns are the section: held as far as reached.** By reading, `columns_at`'s enclosures, `across` as a lower bound of the sine, and the pad are sound. I took no points of my own against the certificate; the volumes agree to about 1e-9.
4. **A strip's measure: held.** By reading, `stepped_parts` is Green's sum and its self-meeting test is complete. Five successive turnings of one upright thread were right. The same run's leaning half died of memory at its first cut, so repeated steps leaning were not reached. A wall with a hole is refused (MINOR 1).
5. **`past_a_screws_faces`: held.** 4,486 readings (two threads on different axes, two tapped holes, a closed threaded hollow): 0 wrong, 0 undecided.
6. **General readings, for other surfaces: not reached by a probe of mine.** By reading I found no wrong answer in `walk.rs`, `spline_wall.rs`, `chord_join.rs` or `within_band.rs`. The existing tests around them pass on this head: geom-brep `curve_face` 516; topo `ring_path` 67, `chord_join` 94, `solid_contain` 67, `quad_lane` 33, `spline_` 420.
7. **Every refusal is typed, true and helpful: broken.** All are typed. MAJOR 2, MINOR 1, 2 and 3 name no way through, or one that does not work. Near the crest nothing was answered wrongly: M6's crest from -10,000ε to +10,000ε, and its root up to +30ε. A bent peak and a box's outer corner were tried at a few radii only.
8. **Independent of order, hand and place: broken by place, held by order.** Four scenes in all four orders agree. MAJOR 2's refusals and MAJOR 1's aborts depend on the stance and on where the outline starts.
9. **The rows are true and cover the refusals: broken.** The unit's row says "anywhere along the thread"; the mesh row is understated; four refused classes have no row (whole-turn stop, holed wall, corner radius, round wire). The crest, cone and long-thread rows read true.
10. **The tests can fail: partly broken.** 23 mutants against 12 tests of the screw suites at ε 1e-9, then against the unit tests of geom (14 mutants), geom-brep (11) and topo's `stepped_parts_rows` (2).
    - *Killed by the suites:* a column at the chart's end losing its end (2), Touch as Apart (9), Touch as Shared (10), Shared as Touch (11), faces of other kinds left out of the reach (16), an edge past the end read against columns (20), `Along` with Touch let through (21).
    - *Killed only by a unit test:* the bend bound times 0.1 (24); every strip taken and none given back (13); no self-meeting check (14).
    - *Survivors:* no `room` in `columns_at` (1); `across` = 1 (3); `off_radius` without its slack (4); the certificate without the axes' distance (5), with pad 0 (6), with its residual 0 (7); `screw_parts` without the height slack (8); a wall that stops short of the radius kept as a column (12); `ScrewPatch` reach 0 (15); another screw's reach taken as this one's (17); the side at infinity never taken from the axis (18); a rim's known row never used (22); `along_column` without its lean (23).
    - *Notable:* under 13, T−C for H -1 to 1.3 of a 3 mm thread reads 5.098e-8 for 4.109e-8. Only the unit test sees it, and no body in the suites does: the "stop anywhere" tools all run out of the far end, where nothing is given back. Survivors 17 and 18 hold at 1e-9 only: 18 is the shortcut that the 1.37e-12 run needs. My own two-thread probe does not see 17 either, since its base plate reaches farther than both threads.
    - *The three ε:* both extra rows are selected for these tests and no test stands down, but for `a_point_beside…` accepting `RayExhausted` below 1e-10. At 1.37e-12 all 8 that finished pass (up to 572 s), and a ninth is MINOR 5; at 1e-6 they are red (MINOR 4).
11. **Bears a cone and a crest-wide cylinder: held, by reading.** `ScrewStand` has a place for both, and the two rows state truly what each needs. The iso-line assumption (`KnownLine`, `chart_line`, `column_of`) is what a cone's flank will have to leave.

## Deviations

- Crest or root radius, cones, and the time on a long thread: disclosed, with rows.
- M6 at 1e-6 refusing: disclosed. The tests being red there: **SILENT**.
- "Stopping anywhere": not so (MAJOR 2), **SILENT**. Holed walls, corner radii and round wires: **SILENT**.
- Heights at a knot now building: the `walk.rs` change is disclosed, its effect on meshing is **SILENT**.

## Scores

- **Idiom and structure: 4.** The column answer sits beside the row answer at each stage and nothing marches; a few copies (below).
- **Test quality: 3.** Closed forms and 20 turns are good. One section, one start and one radius carry the "anywhere" claim, and 13 of 23 mutants live.
- **Honesty of docs and comments: 3.** The crest case and the times are told plainly. "Anywhere along the thread" and the mesh row are not true as written.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. The ones that matter most are marked **(!)**.

- **(!) Q1. `part_of` is `cut_arc` again.** `crates/topo/src/boolean/reduce.rs:4991` and `crates/topo/src/chord_join.rs:3598` both cut a spline between two of its parameters by the same two `split_at`s and the same end tests. They are in one crate. I would look for more under the names "span", "piece" and "over". `sure`
- **Q1. One closure under two names.** `crates/geom/src/surfaces/screw_fit/stand.rs:204` (`same`) and `:240` (`equal`) are the same body, one function apart. `sure`
- **(!) Q1. `limbs` and `column_limbs` run in parallel.** `crates/geom-brep/src/ssi/square_row.rs:189` and `:262` share the weight test, both decisions with their refusals, and the certificate literal; only the two bounds and the pad differ. The next line of a chart (a cone's row) would make a third. `likely`
- **Q1. Two `KnownRow`s remain.** The unit renamed its own to `KnownLine`, and `ssi/boundary.rs:1246` and `pair_section/spline_pair.rs:62` keep the old name for other things. The rename helps; the two left are still easy to confuse. `unsure`
- **Q5. `square_row` now does columns.** The modules `ssi/square_row.rs` and `spline_implicit/square_row.rs`, and the decision enum `SquareRowRead` (`:53`), are named for a row and a square plane. A refusal's diagnostic prints its predicate by that name, for a cylinder too. `likely`
- **Q3. "Anywhere" is six heights at one start.** `screw_walls_turned_and_bored.rs:186`. The name promises what the premise leaves out, and that is where MAJOR 2 lives. The file fixes `(0.1 * P, 1.0)` in three places (`:92`, `:171`, `:189`), and that is the class. `sure`
- **(!) Q3. The certificate is tested only through bodies that come out right.** Any charge can be zeroed and the bodies are the same, so a loosened certificate is invisible. `limbs`' own rows show the form that would see it. `sure`
- **Q5. A column that is an end of the chart is carried through five types and never cut.** `ScrewColumn::end`, `KnownAt::end`, `KnownLine::end`, `boundary_iso_u` and `RadiusColumn::end` exist for a corner radius, and every cut that I tried at one refuses later. It reads as support that is not there. `likely`
- **Q2. The same `cover-reader` line twice, three lines apart.** `crates/topo/src/solid_contain.rs:1438` and `:1441`; also four near-copies in `boolean/screw_parts.rs`. A lint's price, but the text says nothing new each time. `likely`
- **Q7. `Boundary`, `Clear`, `Columns` and `None` are matched in four places in `spline_face`.** `reduce.rs`, from `against_a_screw`'s call on. Each arm is explained by a comment about what the others did. I had to hold all four to follow one. `unsure`
- **Q7. Two hand-picked numbers in turns and a 64.** `screw_stand.rs:270`, `:274`, `:298`. `BESIDE` and `ON_A_RAY` say what they are; `64.0` does not, and nothing shows what would go wrong at 8. `likely`
- **Q4. The "Not yet" list in `[sweep.screw]` is short.** `crates/sweep/README.md:192` lists the cone and the crest's width. The refused classes above are gaps of the same rule, and a reader who searches there will not find them. `sure`
- **Q6. The times in `work/newverbs/a-long-threads-column-…` and in `.config/nextest.toml` were taken with other work running.** The row says so, which is right. Nothing takes them again. `unsure`
- **Q8. `reduce.rs` grew by about 340 lines for one surface.** `boolean/screw_parts.rs` was made in the same PR and holds 69. The column reader (`KnownColumns`, `column_meetings`, `column_of`, `column_is_known`) reads as its content. `likely`

## What I ran

At opt 1, ε 1e-9 unless said, 4 cores.

- 528 random operations; about 200 staged and swept ones (ends, axes, heads, grooves, steps, radii, whole turns, orders); 20 M6 grooves; 4,486 point readings.
- The unit's tests at 1e-6 (9 of the two suites, then 7 of `screw_walls_cut_square` on head and base) and at 1.37e-12 (8 pass, 1 stopped at 900 s).
- 23 mutants x 12 tests, and the unit tests named under claim 10.
- geom-brep's `curve_face` and topo's five filters named under claim 6, with the mutant switches in the tree and off.
- `work.py lint`: 0 problems. `ci-filter.py --files`: every tier, both extra ε.

**Not run or not finished:** the hosted gate; the full suites of any crate; sweep's slow set at large; the three other `twenty_turns` quarters; clippy and the repo's lints; any probe of mine at 1.37e-12; a release build for times (so I judge no time); an A/B of non-screw spline walls (claim 6). My corner-radius, step and groove sweeps timed out or ran out of memory part way, as said above. Some random scenes did not finish in 45 s and are not in the counts.

**Time lost to a queue:** about 2 min, to my own earlier build. About 32 min more went on one build of topo's unit tests, after a first try was killed for memory. I read nothing of the other reviewer's.
