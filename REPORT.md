# Third reading, of the delta f207d9305fb..9e4f5e87497

## Verdict: MERGEABLE, for this delta

The reds of the second reading are green on the unmodified head at all three tolerances: 25 of 25 tests at each of 1e-9, 1e-6 and 1.37e-12 (every caller of `measures` and `as_wide_as_charged`, the shank, neck and bolt rows, the vertex rows and the new ones). The rest of the suites was not run. Two notes, both on comments.

1. **An interval's width: holds.**
   - No side is taken whose lean shows: `runs_along` also asks that all the lean may be is at most 0.01 of the tolerance (`sweep/src/screw.rs:927`), whatever the 16 allows. Of 300 000 boxes a tolerance, the most that a taken side may lean is 0.0099 of it at 1e-9, 0.0100 at 1.37e-12 and 0.00008 at 1e-6.
   - With 16, no side turned by an angle known to a point, by one product or by one sum is missed, of 100 000 each. Degrees by way of an interval's own π miss 2 in 100 (19 allowances), which the doc covers as an angle made in many steps.
   - Two lanes: one thread of 1.3 turns, a cylinder at `f64` and a fit at `Interval`, asked of 70 points 20 tolerances either side of the crest and the root and on the crest, at 1e-9 and 1e-6. None exclude each other; 6 and 3 differ by a refusal at `Interval`. The cut by a plane that I tried refuses at `Interval` for the cylinder and the fit alike, so there is no second answer to compare there.
   - **NOTE** (`:873`): "a box of a parameter that turns the side by more than some 1e-14 is wider than this" is true of the side and not of the axis turned alone. Beside a side of length L at distance s the box may be some 1e-14·s/L, and half-boxes of 1e-11 were taken. The 0.01 still bounds it.
2. **The widths: derived.** Each part is in `geom-brep/src/props/quad/rotational.rs`: the area pad e·M at the density r, and `chart_term_pad`'s half ribbon e·L/2 and 3/2·e·M at |c| summed by coordinates. A third of both, either way, is the formula. At 1e-9 the nine widths I read are 1.0013 to 1.0088 of it, over charges from 0.09 to 0.46 of the tolerance over the area and with the leaning axis that broke 1.35. The upper limit is `Settle::Resolution`'s own meter, width(flux)/(3·area) at most the tolerance.
3. **What they can do at the other tolerances: nearly all, and they say half.**
   - 1e-6: the charge is under a thousandth of what is asked, and nothing finer than the tolerance may be asked, so no width can tell there.
   - 1.37e-12: the lower limit reads nothing of the pad either. The quadrature's excess is 2.5 to 29 times the charge, so the rows stay green with no pad at all.
   - **NOTE** (`sections_swept_along_a_screw.rs:189-192`, `a_threads_crest_is_a_cylinder.rs:457`): "Red where" holds at 1e-9 alone. The doc says that the upper limit is not read below 1e-9, and not that the lower tells nothing there, nor anything of 1e-6. One sentence would do, naming the `helix_edge` row, which is red without the pad at all three (second reading). A larger budget might bring 1.37e-12 within reach; I did not try it.
4. **The new rows can each fail.**

| Row | Red under |
|---|---|
| `a_side_runs_along_its_axis_where_its_angle_is_known_to_an_interval` | 8 in place of 16 |
| `a_crest_of_either_form_is_one_body` | a million in place of 16; the cylinder's radius 2 tolerances off at `Interval` |
| `a_washer_is_asked_as_far_out_as_the_edge_could_cross_it` | the band not read over the climb |
| The widths, at 1e-9 | no pad, no helix's part, pad ×10 |

Mutants are in `review-mutants.patch`, remade for this head; `last_lanes` is in `mend_probe.rs`.

---

# Second reading, of four mends, at f207d9305fb

Asked of the operand order, when a side runs along the axis, the thread's vertex, and the rows on volume and widths; nothing else was read. "Clean" below is the head's own sources with the four screw test files built as one binary.

## Verdict: NOT-MERGEABLE-AS-IS, for the fourth item alone

The first three mends hold: nothing that I built came out wrong. The fourth leaves a row red at 1e-9, and more at 1e-6 and 1.37e-12, because its limits are fitted to what was printed. All of it is in tests.

| | 1e-9 | 1e-6 | 1.37e-12 |
|---|---|---|---|
| The screw rows, clean | 79 of 80 pass, 1 red | 69 of 80 pass, 11 red | partial: 3 red found |

## Findings

1. **MAJOR. `measures` is red on the unmodified head** (`sweep/tests/sections_swept_along_a_screw.rs:192`: width from 0.85 to 1.35 times the charge, plus 5e-8 of the volume).
   - At 1e-9: `either_hand_and_either_side_of_a_leaning_axis`, whose second case is 1.48 times the charge. It fails the same way each time.
   - At 1e-6, nine: that one, `a_long_rod_stands…`, `a_long_spring_stands…`, `a_rod_and_a_spring_of_a_turn…`, `a_screw_body_moves_and_mirrors`, `an_outline_starts_anywhere…`, and the three `a_rod_of_twenty_turns_starts…`. The width there is 13 to 81 times the charge: it is the quadrature's, at the resolution asked for, and 5e-8 of the volume does not cover that.
   - At 1.37e-12: `a_long_rod_stands…` and `a_section_of_arcs_is_swept`, for the same reason.
   - The old limit passed at all three tolerances.
   - 1.35 is no property of the code. The pad is taken at `|lever|` (`geom-brep/src/props/quad/rotational.rs`, `chart_term_pad`), the chart origin's offset with its components' magnitudes summed. So it changes with how the axis leans (by up to √3) and with where the axis stands, and the cylinder's radius does not bound it.
   - A mend: compute the charge at that lever, and add a term for the resolution that the row asks for, in place of 5e-8 of the volume.
2. **MAJOR. `a_threads_volume_is_known_to_what_its_walls_are` is red at 1.37e-12** (`sweep/tests/a_threads_crest_is_a_cylinder.rs:494`, `share <= 0.5`): 0.69 at 0.6 turns. At 1e-9 the shares are 0.11, 0.34 and 0.47, so they do grow with the turns over this range, and 0.5 sits just above the last. At 1e-6 they are 0.02 or less, and the row tells no mutant of the pad from the head.
3. **MINOR. Two new rows on shanks are red at 1e-6** (`a_threads_crest_is_a_cylinder.rs:111`), since they list the refusals of a loose tolerance and allow no success.
   - `a_shank_as_wide_as_the_crest…`: M3 refuses with `CurveMeeting`, which is not listed.
   - `a_shank_joins_a_thread_of_several_starts`: a neck on two starts now joins, and the row panics on the `Ok`. Every union of mine that built at 1e-6 has the right volume.
4. **MINOR. Eight times the count is not an upper bound at `Interval`** (`sweep/src/screw.rs:877-880`, `:916`).
   - The comment takes a corner as 14u wide across the axis. The sine's and the cosine's 8u each reach both coordinates, and both coordinates lean across the axis. That is up to 8·(|cos|+|sin|)·(|x|+|y|)/size = 16u a corner before the products, so about 40u a side, with the axis' own width on top. The allowance is 48u.
   - Measured: up to 8.33 allowances. 11 of 100 000 sides turned at random are not taken at `Interval` and are at `f64`, and 23 of 100 000 near the eighths of a turn. One: angle −2.4470007266730778, radius 0.1111608386674007, from 0.10019762392708328 to 0.10031477253333267.
   - Where the angle is itself a sum or a product formed at `Interval`, 13 to 15 in 100 are not taken (up to 12.2 allowances).
   - It fails safe, to a fit. But one document then has a cylinder and its edge in pieces at `f64`, and a fit and a whole edge at `Interval`, under other names. I did not run a document to see it.
   - Twelve would cover the first case and not every sum of angles. A bound read from the angle's own width would cover both.
5. **MINOR. The reach of a thread's vertex is untested** (`topo/src/boolean/reduce.rs:1211`). With `/ rise` taken out, so that a face counts as clear nineteen times nearer, the author's two rows stay green at 1e-9 and 1e-6. Their hole is 1.2 times the crest (`a_threads_crest_is_a_cylinder.rs:616`), far past either reach. A hole at half the reach and one at three times would hold it.
6. **NOTE.** The comment at `reduce.rs:1210` is not true of a tilted plane: the edge bends, and can cross farther on than `band / rise`. Nothing depends on it (item 3 below).
7. **NOTE.** Taking out the door's reading of a kept edge (`topo/src/attach.rs:1099`) turns no row red. The class reading has read that edge already, so this is a second check with no row.
8. **NOTE.** In `f64` a section moved by about its own size, so that it lands near the sketch's origin, can also lose its cylinder: 357 of 400 000. `sweep/README.md` says so only of one "moved far off and back".

## Item by item

### 1. The operand order: holds
1, 2, 3 and 4 starts, upright and leaning, both hands, crest and root, 12 threads in all. At 1e-9:
- **Unions**, each in both orders: a bar at either end; head and shank first and then the thread; the thread joined at both ends, one after the other and both bars at once as one body of two solids; a shank at one end and a neck at the other; two threads on one shank. All built, with the right volume, solids and tier 3.
- **Cuts** from a block: tap then bore, bore then tap, two bores then the tap, tap then two bores, and the bolt at once. 120 of 120 right, to 5e-17 m³ (my first closed form for the block was wrong; the lines were reread with the right one, and the corrected probe agrees at 1.37e-12).
- A bar as wide as the crest or the root **all along** the thread refuses typed ("a corner of its section on the cylinder"), for union, cut and shared part. That is the limit that the message states, and no part of this mend.

At 1.37e-12 every line reached is right (309; the run was stopped by its time limit, so not all were). At 1e-6, 165 unions built and are right, and 50 cuts, and are right; the rest refuse typed.

### 2. When a side runs along the axis: the count holds at `f64`, and the 8 does not at `Interval` (finding 4)
- By my derivation a corner is off across the axis by at most (1+√2)u of its distance, so 4.83u for two; the axis and the angle add at most 6u of the length. 6u·(size + length) covers both.
- Measured over 400 000 random angles a row, with sizes from 0.1 mm to 1 m and sides from a thousandth of that to ten times it: 2.1 to 2.3 turned, 3.3 with the axis by degrees and back. None refused.
- **A side that leans for real is not taken**: of 40 000 each, none at 2 allowances or more in either lane, and 30 (`f64`) and 124 (`Interval`) at 1.4. The most that one taken leans is 8.5u of its reach, rounding included.
- Ten times less or a thousand times more in the count turns rows red, as do 1 and a million in place of 8.

### 3. The vertex: no body found that is now served wrong
- **By reading.** The skipped read only asks whether the vertex lies on the face. `comes_within` says "clear" only when the vertex's foot is off the region, with its boundary farther than the reach, which is never under 10.5 ε. So that read could only have answered "not on the face", or refused. Crossings are found apart from it, and one that the end owns is within the band of the vertex, so not in a clear face.
- **The other callers.** The question also left `vertex_on_plane`, which the line lane and `read_lying_in` use. A thread's edges are no lines, so neither meets such a vertex on one.
- **The reading by itself**, against distances measured densely: 13 bodies (polygons, a disc, a pin, washers, a crescent, a section of a thread, a tapped plate), 78 000 points a tolerance, at 1e-9, 1e-6 and 1.37e-12. Never "clear" of a face that is near.
- **Whole operations**, five to a scene, rims at 0.2 to 10 times the reach, planes 0 to 15 ε off, tilted ends included: no wrong volume, count of solids or tier 3 at 1e-6 (334 scenes), 1e-9 (327) or 1.37e-12 (74).
- At 1e-6, 150 operations are served that the old answer refused, all right, and none went the other way.
- Faces that do cut the thread and are clear of its vertices, a ring inside the flank, are served right at 1e-9.
- Calling every face clear turns the author's row red, as do never skipping the read and always refusing.

### 4. The limits

| Limit | Derived or fitted | Mutants, at 1e-9 |
|---|---|---|
| The volume row, `lo <= want <= hi` (`:474`) | In part. The pad is a true bound for the edges, but nothing charges the flanks' own fit, so that the written thread is inside is observed. A tenth of the pad still holds it | **The pad does hold the bracket**: without it, or without the helix's part, red at 0.6 turns |
| `share <= 0.5` (`:494`) | Fitted | Red: pad ×10, helix's part ×2, ribbon uncharged (0.501 for 0.465, by luck) |
| `measures`, 0.85 to 1.35 and 5e-8 | Fitted | Red: no pad, no helix's part, ribbon uncharged, pad ×10 |
| `helix_edge.rs`, `most <= env` | Derived | Red: no pad, no helix's part, half or a tenth of it |
| `helix_edge.rs:203`, `env <= 20·most`, `most > 1e-14` | Fitted, with room | Misses pad ×10 |
| `screw_fit.rs:1550`, `most <= off` | Derived | Red: half, a tenth |
| `screw_fit.rs:1550`, `most > off/20` | Fitted | Red: ×2 (by `off <= hull_sup`, which is derived) |

At 1e-6 the volume row stays green under every one of these mutants; the `helix_edge` and `screw_fit` rows do their work at all three tolerances, but for half the helix's part in `helix_edge` at 1.37e-12. `measures` cancels a mutant inside `ScrewNet::helix`, since it takes its charge from there; the `screw_fit` row catches those.

The earlier survivors `pad-none`, `pad-no-off` and `ribbon-uncharged` are now caught at 1e-9.

## What I ran, and what I did not
- `crates/sweep/tests/mend_probe.rs`: `mend_joins`, `mend_within`, `mend_clear`. It and the mutants need `review-mutants.patch`, remade for this head. `review_lean_random` and `review_lean_real` are in the patch, in `sweep/src/screw.rs`.
- `topo`'s `one_record`, `attach` and public-door rows at 1e-9: 114 of 114, so the earlier red there is mended. Taking out `unstated` turns two red.
- Not run: the rest of `topo`'s tests, `editor-core`, `step-import`, and the screw rows at 1.37e-12 from end to end. Of those, 24 passed and 1 failed before I stopped the run, and ten that call `measures` or stand near them were run apart.

---

# Review of PR 12428 at 17bc5d88db5: a thread's crest and root as cylinders

Full review, letter H, one of two. Unit: `git diff e5ff1672a73..17bc5d88db5`.
Started 2027-01-02 04:34 UTC, reported 2027-01-02 07:27 UTC.

## Verdict: NOT-MERGEABLE-AS-IS

The geometry is right: I found no wrong body, no wrong point and no volume bracket that misses. Three things stop it:

1. The ordinary bolt joins in one order of operands only. The other order refuses and says "this is a kernel defect; report it".
2. Turning the axis by half a turn in a document takes away 44 of a spring's names, and the unit's own test of that is red.
3. Two more tests are red because of the unit: one in `editor-core` and one in `topo`.

## MAJOR

**M1. A shank of the thread's own radius joins only when the thread is the first operand, and a thread of two or more starts joins in neither order.** DEMONSTRATED.
- **Where**: the refusal is `BooleanError::OneRecordUncertified`, worded at `crates/topo/src/boolean/mod.rs:8704`. The act is `Body::one_record` (`crates/topo/src/one_record.rs:1331`).
- **Input**: M6 x 1, `Sec::iso(3 mm, 1 mm)`, 2.3 turns, and a bar of radius 3 mm on its end. `union(thread, bar)` builds and `union(bar, thread)` refuses. That held in all 16 cases: crest and root, top and foot, both hands, upright and leaning, at 1e-9 and again at 1.37e-12.
- **The bolt**: M3, M6, M8 x 1 and M12, both hands, two poses. `union(union(head, shank), thread)` refuses 16 of 16 at 1e-9 and at 1.37e-12. `union(thread, union(head, shank))` builds 16 of 16. A user who draws the head and the shank first meets the refusal.
- **More starts**: with 2, 3 or 4 starts both orders refuse, so a multi-start thread gets no nominal shank at all.
- **What the user reads**: "a Nurbs carrier whose description names no surface, cannot be certified in this build … There is no way through: this is a kernel defect; report it". Main refuses the same scenes with a refusal that names the way through (a little wider or thinner), and that way still works here (crest + 2 µm joins).
- **Likely cause, by inspection**: gluing two faces on one cylinder keeps the first operand's record. When the thread's crest is the one moved, its helix edges, which are splines described on the flank, have to be certified again on the kept record, and no lane does that. With several crests one of them always moves.
- **Why no test saw it**: every join of the unit is `union(thread, shank)` with one start (`crates/sweep/tests/a_threads_crest_is_a_cylinder.rs:75`). Neither the PR, the row, `crates/sweep/README.md` nor `docs/KERNEL-VERBS.md` says that the order matters. SILENT.

**M2. Turning the axis round turns a cylinder back into a fit, and its edges lose their names.** DEMONSTRATED, by the unit's own test, which is red at 1e-9, 1e-6 and 1.37e-12.
- **Where**: `Stood::round` (`crates/sweep/src/screw.rs:791`) asks for an exact zero in the sketch's numbers. `the_names_survive_the_climb_the_hand_the_axis_and_the_turns` fails at `crates/editor-core/tests/a_document_sweeps_along_a_screw.rs:705`, slot `AxisLine(Spin)`.
- **What happens**: the spring has 67 names before the axis is turned by π and 27 after. 24 `SubArc` edges and 20 `SubArcJoint` vertices go, and 4 whole edges come. The likely reason is that a direction turned by the `f64` π is off by about 1e-16, so no side is exactly parallel to it.
- **For whom**: anyone whose selection, fillet or measure names such an edge. By inspection the crest's diameter and the nominal shank go with it, since both need the cylinder.
- **The class**: any axis direction that is not written exactly. In the kernel, axes along (0.6, 0.8), (3, 4) and 30° gave a fit for every side that I drew parallel to them. Axes along x, −y and 45° gave cylinders.
- **The page**: `crates/editor-core/src/names/README.md:394` says, in this diff, that every name survives an edit of the axis. It does not.

**M3. Three tests are red because of the unit, and the PR names none of them.** DEMONSTRATED.
- `the_names_survive_the_climb_the_hand_the_axis_and_the_turns`: M2.
- `a_square_wire_spring_keeps_a_face_to_its_axis` (`a_document_sweeps_along_a_screw.rs:258`): it expects a wall to stand at two places, and the new cuts add two more (902 and 1902). Red at all three tolerances. The test was not brought up to date.
- `topo` `live::tests::the_public_surface_door_is_read_only_outside_the_crate`: `helix_edge` reads a face through `Body::face_surface` (`crates/topo/src/props/quad_lane.rs:887`), which that gate forbids inside the crate. The unit's line is the only one it lists. The PR says that "the gates pass".

## MINOR

**m1. No test sees the volume's pad, which is the new proof in the unit.** DEMONSTRATED. With the pad taken out of `TrimEdgeQ::of_helix` (`crates/geom-brep/src/props/quad/helix_edge.rs:78`), or only the helix's stray, or with the ribbon's share dropped (`quad_lane.rs:845`), every test that I ran stays green (44 at each of 1e-9 and 1e-6; for the stray at 1e-9 and the ribbon at both, 10 longer ones too). Without the pad, 6 of 18 brackets at 1e-9 no longer hold the screw's own volume. `measures` cannot tell, since it also allows a quarter of a tolerance over the area. Nothing tests `ScrewNet::helix` or `of_helix` directly.

**m2. A face that the thread never reaches is refused for its plane.** DEMONSTRATED. `examine_pair` asks `a_threads_vertex_is_told` of the plane, which has no edges (`crates/topo/src/boolean/reduce.rs:1920`). A washer with a clearance hole of 1.2 radii, and a blind bore of half the root's radius, both refuse when their plane is from 0.06 to 10.3 tolerances off a vertex's height. Main builds them at 1e-9 and 1e-6. At 1e-6 that is a band of 21 µm each half turn for every flat face about a thread. The refusal calls it a vertex "on a face" that is 0.6 mm away. The README and the row speak only of a thread cut by a plane or a tool's end.

**m3. At 1e-6 no nominal bolt joins, and the PR's body does not say so.** DEMONSTRATED, 0 of 16. The row's "Done when" asks for the bolt "at three tolerances" (`work/newverbs/a-side-along-the-axis-draws-a-cylinder.md`). The finethread row and a test's comment do say it. Done-when not met, and SILENT in the PR.

**m4. The row asks for the bolt's STEP file and no test writes one.** I wrote 16 at 1e-9 and 16 at 1.37e-12, and each has 3 cylinders and 2 splines. I did not read one back.

**m5. Nothing tests a plane closer to a vertex than one tolerance.** With the near end of the band raised from "the climb times the tolerance" to 0.9 of a tolerance (`near` in `a_threads_vertex_is_told`, `reduce.rs:1195`), all 45 tests pass. Planes 0.06 to 0.5 of a tolerance off then refuse under another name, "where the surfaces of a face of each solid meet". The unit's test steps from 0 to 1 (`a_threads_crest_is_a_cylinder.rs:444`).

## NOTE

- **n1. The scan beside `FIRST_CUT` does not match the PR's own table.** I reproduced the table to its rounding. Its columns average 3.2, 3.9 and 8.1 %, and the comment says 2.3, 2.7 and 8.3 % (`screw.rs:1567`). "No place is better by more than a thirtieth" also looks wrong: by my scan, 0.498 of a half turn gives 2.9, 2.6 and 5.2 %. It would sit by the quarter turns that people write, which may be the real reason against it, and the comment does not give it. No script or register takes the scan again.
- **n2. `carrier_metric_length` past the ends of the knots is no bound.** Main's is none there either, and I know of no caller that asks.
- **n3. A full turn of `topo` also fails on** `every_withdrawn_tolerance_stays_withdrawn`, `a_fan_mev_rebases…` and `production_reads_an_edges_curve_only_through_the_view`. All three have rows under `work/green/` as red on main. `cone_fuzz::the_consumers_paths…` failed once and passed on its own, and has a row too. I did not run them on main.

## The claims

1. **No wrong body: held.** Against main, scene by scene, each run stopped by a time limit: 375 scenes common to both at 1e-9, 170 at 1e-6 and 170 at 1.37e-12. No disagreement. The only flags were my own mesh limit being too tight, on both trees. Springs (160 at each of 1e-9 and 1e-6) and outlines that close within a tolerance (324 at each): no wrong body.
2. **A cylinder exactly where the numbers say so: held in the kernel, broken as the user sees it** (M2). Sides off by 1e-18 m up to 20 tolerances stayed fits.
3. **A point near a cylinder is read right: held.** 12 models at 1e-9: 13 754 clear points, none wrong and none undecided. At 1e-6 and 1.37e-12 the runs were cut short, with none wrong. At 1.37e-12 main leaves undecided many clear points that this head answers.
4. **The pad holds and is charged to every reader: held, and untested** (m1). 36 brackets (6 sizes, 0.6, 3 and 20 turns, at 1e-9 and 1e-6) all held. The edge was at most 0.051 of a tolerance off its helix.
5. **The length is a true bound: held.** 24 000 stretches, with repeated knots, weights from 1e-3 to 1e3, reversed and as intervals: never short.
6. **A cut near a vertex builds or refuses with a distance that works: held.** 480 first tries at each of 1e-9 and 1e-6, and all 144 faces at each that I moved by the stated distance then built. At 1e-6, 48 tries clear of the band refuse for other reasons, and where main reached the same scene it refused too.
7. **Nothing lost but that band: broken in its edges.** No other loss in the scenes of claim 1, and 24 scenes gained at 1e-9 and 10 at 1.37e-12; at 1e-6 two more are measured. But the band also takes faces clear of the thread (m2), and M1 trades a refusal with a way through for one without. The pitch table is right.
8. **The loosened limit still bites: held, and it is loose.** On an M6 of three turns, by my arithmetic, a volume could be wrong by about 2.5e-6 of itself at 1e-9 and pass, and by about 1.4e-3 at 1e-6. The bracket needs about 0.02 of a tolerance over the area there and is allowed 0.3, so one that grew tenfold would pass. The wider bracket left no body unmeasured that main measures.
9. **Names hold: broken** (M2). Adding turns keeps them by the test's own assertion, which the red at `Spin` stops it from reaching. An old saved name of a whole edge beside a crest names nothing now, and by inspection refuses typed.
10. **The table of reds is right: broken** (M3). For the screw tests themselves it held: 64 of 64 at 1e-9 and at 1.37e-12 without the 20-turn ones, and 72 of 72 at 1e-6 with eight of those, the four unpinned ones among them. Two of the four 20-turn square-cut tests also pass at 1e-6; the other two were still running when my time limit stopped them.
11. **The tests can fail: in part.** See the table below.
12. **The structure will bear a helix edge: in part.** What would have to come out again: `ScrewSeam::ByHalfTurns`, `FIRST_CUT`, `half_turns` and `cut_at`; `VertexFaceRead::AlongThread`, `Coincide::ThreadVertexOnFace` with its lever and `PAST_THE_BAND`; the private reading in `helix_edge`; and the `SubArc` names on the edges. The last is the costly one: those names reach saved documents, so they change twice. `Stood::round`, `rim_arc`, `Carrier::held` and the length bound would stay.

### Mutants

| what was changed | result |
|---|---|
| a side within 1e-9 counts as round | killed at 1e-9 and 1e-6 |
| two round sides in one line both kept | killed |
| first cut at half a turn, at the golden ratio, or near a written height | killed |
| pad removed | **survives** at 1e-9 and 1e-6 |
| helix's stray left out of the pad | **survives** at 1e-9 and 1e-6 |
| pad much too large | killed |
| ribbon not charged for the pad | **survives** at 1e-9 and 1e-6 |
| length: whole carrier, one end's span, one control short | killed by `metric_length_rows` |
| near a cylinder: old reading, always refuse, or always hold | killed |
| vertex of a thread's edge not told apart | killed at 1e-9 |
| near end of that band at 0.9 of a tolerance | **survives** at 1e-9 |

## Deviations

- **Disclosed**: cylinders that reach along the thread refuse; a crest drawn in two halves stays a fit; the wider bracket; the loss at 1e-6 by pitch; two threads on one helix; the wording of `[sweep.screw]`. On the last I agree with the PR: what was ratified in PR 10203 does not include "every wall is a fit".
- **SILENT**: the order of operands and multi-start threads (M1); names and cylinders lost when the axis turns (M2); the reds (M3); faces clear of the thread (m2); the bolt at 1e-6, in the PR's body (m3).

## Scores

- **Idiom and structure: 4.** The choice by exact numbers, the one-place `Carrier::held` and the reuse of `SubArc` are good. Against it: a crate gate broken, and the cut edge spreads into names, refusals and the README.
- **Test quality: 3.** The round-side, cut and point tests are sharp and say what reds them. The joins are tested one way round, and the pad not at all.
- **Honesty of docs and comments: 3.** The losses are mostly written down with numbers. But "the gates pass" and "every name survives an edit of the axis" are false, and the scan's numbers disagree with the PR's.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for `screw.rs` and `quad_lane.rs`. **The ones that matter most are S1, S2 and S3.**

**S1. The near-surface reading was mended for two kinds of face out of several (Q1, Q4).** `crates/topo/src/solid_contain.rs:2963`, and the arms from 3038 on. Planes and cylinders now ask whether the face holds the foot of a point in band. The elliptic cylinder, the cone and the sphere patch have the same shape of code and still refuse on the elevation alone. A point in band of a cone beside its face is therefore undecided where the same point by a cylinder is answered. This is the class of the bug that the PR mended. Confidence: sure of the difference, likely that it matters.

**S2. Two copies of how far a wall strays from its screw (Q1, Q2).** `crates/geom/src/surfaces/screw_fit/stand.rs:409` and `screw_fit.rs:1082`. `ScrewNet::helix` says "As the certificate has it (`certify_screw`), but for the section's own fit" and then writes the sum out again. Nothing ties the two, and by m1 no test would notice if they drifted. Confidence: sure.

**S3. A test that gets easier as the thing gets worse (Q3).** `crates/sweep/tests/sections_swept_along_a_screw.rs:467` asserts that eleven turns ask at most eleven times what one does, under the name `a_longer_screw_is_decided_by_no_more_questions`. That allows exactly the growth that the name denies. `a_threads_crest_is_a_cylinder.rs:321` is alike: the doc says a long thread's volume is as close as a short one's, and the assertion allows six times worse. Confidence: sure.

**S4. Counts that a test used to check are gone (Q3).** `crates/sweep/tests/screw_walls_turned_and_bored.rs:447`. The number of walls left used to differ by where the tool stops, from 3 to 5, and now it is 2 everywhere because only fits are counted. How many crest and root faces are left is asked nowhere. Probably the same in `screw_walls_cut_square.rs`. Confidence: likely.

**S5. One number written in many places (Q2).** The first cut is `0.902_427_4` half turns in `screw.rs:1572`, `0.451_213_7` twice in `a_threads_crest_is_a_cylinder.rs` (273 and 443), 451 and 951 in the names test, and "0.451" in prose in `screw.rs` and `crates/sweep/README.md:489`. Moving the cut means finding them all, and the prose will not go red. Confidence: sure.

**S6. A doc comment that its own test contradicts (Q5).** `screw.rs:174` says the last piece is "from a quarter to three quarters of a turn long", and the test's comment at `a_threads_crest_is_a_cylinder.rs:245` says it is never under a quarter. The test's first row is a thread of 0.2 turns with one piece. Confidence: sure.

**S7. Values that stand for "not read" (Q7).** `crates/geom-brep/src/pcurve_cache.rs:4473` returns NaN hulls for the pieces that the edge does not meet, and `pcurve_cache/projected.rs:2946` fills the sector of such a piece with its neighbour's. The NaN at least fails every check. The copied sector looks like an answer. An `Option` would say it. Confidence: likely.

**S8. Arguments paired into tuples (Q7).** `(image, (lo, hi))` in `fitted_lane.rs` and `projected_hull_lane`, and `bernstein_spans_between((lo, hi), &[])` in `crates/geom-core/src/spline/compose.rs`. Each test now passes `(&image, (0, image.pieces() - 1))`, which says "all of it" the long way. Confidence: unsure.

**S9. `round` drops refusals (Q7).** `screw.rs:791`. A radius that the band cannot tell from zero, and a side whose direction is undecided, both become "not round" through `.ok()?`. That is safe, since the fit takes over, but it also changes names and what joins, and nobody is told. Confidence: unsure.

**S10. The scan has no register (Q6).** `screw.rs:1565`. It is a measurement that fixes a constant, with no script, no row that takes it again, and no reason given why not. See n1. Confidence: sure.

## What I ran, and what I did not

Ran, at opt 1 on a 4-core machine:
- The four screw suites: 1e-9 (64 passed), 1.37e-12 (64 passed), 1e-6 (72 passed). The 20-turn tests only at 1e-6.
- `editor-core`'s document screw tests at the three tolerances: 25 passed and 2 failed at each. `a_threads_crest_reads_its_major_diameter`, which the PR says had never run, passes at all three.
- All of `topo`'s library tests at 1e-9, 7 706 listed: 5 failed, as in M3 and n3.
- My probes (`crates/sweep/tests/crest_probe.rs`) on this head and most on main, and 17 mutants (`review-mutants.patch`). The mutants ran against the faster part of the suites, so "survives" means that part.

Did not run: the rest of `sweep`, all of `geom` and `geom-brep`, most of `editor-core`, clippy, the STEP round trip, Python, the names tests of `editor-core` past a time limit (102 passed, and the same 2 failed), any release timing (so "about five times slower" on main is not checked), and any red on main itself. I read nothing of the other reviewer's.

Time lost to a queue: none to others. About 60 minutes went on my own builds.

One correction to the brief: claim 10 takes the PR's list of reds as the thing to check, but that list covers only `sweep`'s screw tests, and the unit's reds are all outside it.
