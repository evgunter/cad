# Review r2 of PR 12078 — "Move the cut faces of a cone, and offset or shell a chamfered hex nut"

Head `c5dc79e929ae`, base `897fa803724e`. Review branch `shell/review-12078-r2` (probes in
`crates/sweep/tests/rprobe/`, deliberate breaks behind `topo::rmut()`, off by default).

## Verdict: APPROVE-WITH-FIXES

Every body the change builds, over 405 probe rows of my own, has the volume of a reference that
does not come from the kernel, and nothing that built on the base changed (123 rows, volumes
identical to the last digit). The fixes: one MAJOR (two doors now answer `Ok` with a body that
cannot be finished, where the base refused typed), and the lists and rows named under MINOR.

## MAJOR

**M1. A move that brings a cone's tip inside its own face returns `Ok` and leaves a body that
does not finish.** DEMONSTRATED, sure.
- `topo::replace_face_offset` (`replace_face.rs`, the plane × cone arm that
  `pair_over_its_span`:7212 now serves): a whole cone (base radius 1, height 1, either way
  up) split by `x = 0.1`, the half without the tip kept, its cut face moved `−0.2` (to
  `x = −0.1`, past the axis). Also the tilted cuts (`tilt 1.2`, `1.9`) moved `−0.35`. 6 rows,
  native and read from STEP. The door answers `Ok`; `finished` then reports
  `ChartSingularityNotAVertex { point: Apex, lies: Interior }` on the cone face.
  On the base all 6 refuse `EdgeSection { verdict: OpenConic { Hyperbola } }`, body untouched.
- `topo::offset_charts_together` (`offset_axial.rs`, `at_its_apex`:1904 and the cap-pair arm
  :2067): a wedge of a whole cone, every chart moved **outward**. 24 rows of 24: four sizes
  (1/16×1/8, 1×1, 1×0.3, 0.2×1), turns π/2, 2π/3, 0.9π, tip up and down. Same finding. On
  the base all 24 refuse `TogetherEdgeDisagreement`. The outward body is real: the moved caps
  no longer hold the axis, so the grown cone's tip lies inside the wall face, which this
  kernel cannot hold without a vertex there. The general door refuses the same wedge
  `ApexWindow` (both ways); the axial and the per-chart doors have no such read.
- Both doors change the caller's body in place, so after `Ok` the caller holds that body. The
  per-chart door's doc promises tier 2 only, so this is inside its letter; nothing wrong gets
  past `finish`. The other half of the same cut (the tip leaving) refuses `CutNotLaid`.
  This is claim 5's outward half, which the author did not run.

## MINOR

**m1. "What still refuses" is not complete (claim 9).** DEMONSTRATED, sure. Three more kinds:
- `ReanchorPastCarrierEnd { gap }`: a move that makes a **neighbouring** open-conic edge longer
  than its minted arc. One flat of a chamfered hex prism moved outward by 0.05 or 0.03 (the
  two flats beside it must each grow their hyperbola past its end); the `x` face of a frustum
  cut by `x = 0.3` and `z = 0.2` moved `−0.05`. Inward moves of the same faces build. New at
  the head (the base refused `OpenConic`). The refusal names the edge and the gap, so the cause
  is not hidden, but `work/shell/reanchor-does-not-extend-a-spline-carrier-the-wall-would-carry.md`
  (P3) does not know that every open-conic edge is now such a carrier, and its rank predates
  "a nut's flat cannot be moved outward alone".
- The general door on a whole cone's wedge: `ApexWindow`, inward and outward, 24 rows of 24
  (same on the base). The body's sentence "so does a wedge cut from a whole cone" holds for
  shell and the axial door only.
- `TogetherAxialCorner` ("a line profile and a plane parallel to the axis meet here off the
  axis…") at a two-surface vertex: a countersunk hole (bore 0.3, 45° countersink) in a block,
  cut by the flat `x = 0.5` that crosses the countersink alone. Shell 0.03 and the axial door
  ±0.03 refuse; the general door builds both offsets to the reference. Same on the base. Cut at
  `x = 0.15` (through the bore too) everything builds.

**m2. No row reads a tip whose cone chart runs against the axial frame (claims 5, 12).**
DEMONSTRATED, sure. `at_its_apex` multiplies the nappe by the sign of
`cone.axis · frame.axis` (`offset_axial.rs`:1918). With that factor dropped (break 52) all 81
rows of the author's seven sweep suites that I ran stay as they are, and so do my 544 other
rows: every revolve mints cone and frame along one direction, and "either way up" in
`a_whole_cones_wedge_hollows_at_its_apex_corner` turns the nappe, not the axis. My row F11 (a
pencil's wedge united from a cylinder wedge and a cone wedge, one of them turned over by a rigid
motion, so the charts' axes are opposed) goes red under break 52 in all 8 of its rows, and at
the head agrees with its reference (axial door in and shell, 0.05 and 0.1). Right, and unpinned.

**m3. The two changes to the crossing gate have no row of their own (claims 6, 12).**
DEMONSTRATED, sure for what ran. The diff adds no test to `shell.rs`. Reverting either change
(break 61: the whole arc's speed in `ArcPiece::split`:5972; break 62: the old `wide` at :6145)
leaves the cut's 11 unit rows green (hosted, `rmut_gate_rows`) and reddens one row of the
author's, `sf2b_r2_probes::a_reflex_wedge_of_the_whole_cone_is_undecided_at_its_apex_corner`,
the row that pins a refusal the PR body itself calls false. When that wedge is fixed the two
changes are held by nothing at the default ε. Bodies that need them at the default ε exist: 20
of my shell rows of whole-cone wedges refuse under break 61 (for one, 0.2×1, a quarter turn, tip
down), and the chamfered prism's shell 0.03 refuses under break 62. The body's "at 1e-9 and 1e-6
the old cut builds it too" is true of its own wedge only.
Four breaks that make the cut unsound: a quarter-size ball (65) reddens two unit rows
(`the_tilted_cut_reads_a_spline_on_its_carrier`, `…a_spiric…`); an undecided reach read as a
miss (66), the speed read at the window's start only (63) and the leftover pieces' ball cuts
dropped (64) redden no unit row; and all four change none of my rows (544 under 63 and 64, 564
under 65 and 66) and, of the author's, only flip the same pinned refusal to "builds". 63 and
64 are weak breaks (n3 says why for 63).

**m4. Change 5 (`pair_section.rs`:2810) is pinned by nothing I ran, and it moves a refusal of
the Boolean's that the body does not name (claim 13).** With the filter off (break 13) the
author's 81 sweep rows and my 544 are unchanged, and the diff adds no row for it; geom-brep's
and topo's own suites I did not run under it. BY-INSPECTION, likely:
`boolean/join.rs::section_unbuilt`:3436 maps only `CarryRefusal::Unminted(why)` with
`why.open_conic()` to `BooleanError::GermSectionOpenConic`. A region-read section whose arc
refused used to arrive as that (`ClassCarrier::ArcRefused.unminted()`, `pair_section.rs`:1214);
it now arrives as `CarryRefusal::OpenArc` and leaves as `GermSectionUnbuilt`. The doc at
`join.rs`:3433 ("an open conic the carry refused as `GermSectionOpenConic`") is no longer the
whole truth, and the body's "for code that matches on it" names `SectionVerdict` only. I found
no input that reaches it. `SectionVerdict::OpenConic`'s other readers (`offset_derive.rs`,
`replace_face.rs`, `step-import/src/build.rs`:2330) read right by inspection.

## NOTE

- **n1. Break 54 is equivalent on everything I ran.** `at_its_apex` with its apex read removed
  (every cone corner takes the face's nappe) changes no row of the author's suites, none of my
  544, and none of F11. The comment at `offset_axial.rs`:1998 ("NOT the face's nappe read a
  second time, and the two cannot be unified") says the opposite, and the new in-band arm
  (:1922) refuses a corner between ε and 10ε of the apex that the nappe alone would answer. I
  have no body where the two differ and the nappe is wrong. unsure.
- **n2. STEP (claim 11).** 124 of 136 rows read from STEP equal their native row. The other 12
  are two bodies (a whole cone and a widening frustum, each cut by `x = 0.3` and `z = 0.2`, the
  corner on the wall) that step-import refuses to read back at all ("a sphere or cone face
  whose boundary's winding about the surface axis…cannot state"). Typed, not from this diff's
  code, but these are bodies the two cuts build and the kernel exports.
- **n3. Cost (claim 7).** `speed_sup_between` on a clamped spline is the bound over the knot
  spans the window meets (`geom/src/carrier_speed.rs`:283, `window_sup`:249), so a piece's
  "own speed" changes only where a halving crosses a knot, and every halving inside one span
  reads the same number again; the per-span bounds read once for each arc give the same balls.
  Over 83 whole shells I saw no cost (20.2 s, 20.7 s with the old `wide`). The per-edge 3× I did not take.
- **n4.** `a_cap_moved_off_a_frustum_wedge_apex_plans_its_wall_edge` is red at the head, as the
  body says (a filed main red). At ε = 1.37e-12 two of my near-parabola splits refuse at the
  split (`KernelLimit`), before any code of this diff.
- **n5. The tracker.** The six rows are P2/M and read true against what I measured (the apex
  tie: `VertexDisagreement`, 0.1 and 0.115 apart, 16 rows). Rows for M1 and m1 are missing.

## Claims

1. **Held.** 22 rows axis-parallel cuts moved (both nappes); 55 rows at tilts 0, ±1e-6, ±1e-4,
   ±1e-2, 0.3 off the parabola's on both sides; 41 on whole cones, across the axis side
   (`x = 0.1` moved to `x = 0.001`), tilted hyperbolas, moves of 0.35 and 0.4; the countersink's
   cut moved +0.05 … −0.25. All agree. Where the move changes the face's edges it refuses
   (`CornerSection NoRoot`, `MovedEdgesMeet`), except M1.
2. **Held.** With an unread component dropped (break 21) the unit row goes red (hosted); no
   wrong branch in 405 built rows, whole cones with the other branch 1 mm off included.
3. **Held.** 29 rows refuse (none builds wrong) with the re-mint removed (break 31); the rest agree.
4. **Held** for line profiles (cone, cylinder) on a prism, wedges and a pencil; a parallel wall
   refuses in true words (by inspection). Circle profiles not probed.
5. **Inward held** (72 axial and shell rows, four sizes, three turns, both ways up; F11). **Outward fell**: M1.
6. **Not settled.** By inspection the finer halving and the per-window speed keep each ball
   around its arc (`between` takes either order; the pieces left add their balls' cuts), and the
   leaf's 2ε reach is inside the joint's 2·kε for any k ≥ 1. My crossing rows (a slab shelled
   past the thickness where its moved flats cross, three slopes, seven thicknesses each) never
   built past the crossing, but they are refused by `MovedCornersPass` before the gate reads.
   No row, the author's or mine, reaches the gate with a crossing that only it would catch
   (m3), so "never misses" rests on the argument.
7. **Not settled**: n3.
8. **Held** on my bodies: 123 rows that built on the base build at the head, to identical
   volumes; no row that built now refuses. The base's 441 refusals became 282 built rows, 125
   refusals, and M1's 30 (+4 of a mis-posed body of mine, below).
9. **Fell**: m1, M1. The refusals I saw name their cause, save that `ReanchorPastCarrierEnd`
   does not say the carrier is a conic's arc.
10. **Held**: 405 built rows against my own references (splits 77, whole cones 41, cut twice
    29, halves offset and shelled 50, wedges 134, a chamfered hex prism 19, a countersunk hole
    cut by a flat 26, a pencil and two lumps 16, slabs 13).
11. **Held** for 124 rows; **not settled** for cones cut twice (n2).
12. **Partly.** Breaks 51, 53 (apex), 31 (re-mint), 21 (pick) are caught by the author's rows.
    52 is not (m2). 61 and 62 are caught only by a pinned refusal (m3). 13 by nothing I ran (m4).
13. **Held by inspection** for `SectionVerdict`'s readers; the Boolean's reader is m4.

## Deviations

Reported and true: the seven changes, the renamed and replaced rows, the main red, the three
kinds that still refuse. Silent: M1; the `ReanchorPastCarrierEnd` kind; the Boolean's refusal
kind (m4); that "its own speed" is a knot span's (n3).

## Rubric

- Idiom and structure: **4**. Small, local changes; the plane × cone arm is a fourth copy of one mint.
- Test quality: **3**. Real closed-form integration rows; none for outward, the opposed axis, the
  gate or change 5, and two rows pin less than they say (Style 4, 5).
- Doc and comment honesty: **4**. The body is exact about what it measured and is least sure
  of; the refusal list and two comments are behind the code (m1, n1, Style 3).

## Style

Questions exercised: Q1–Q8, all. The ones that matter most are marked ★.

1. ★ Q1. `replace_face.rs:7243`, `offset_axial.rs:3145`, `chord_join.rs:2527`,
   `splitting/join.rs:1051`. Four doors each take `section.branch_at(seed).arc(from, to)` and
   map its errors themselves, each with its own seed (the old edge's middle twice, a corner, a
   crossing) and its own refusal words. A fix to how the branch is picked now has four places.
   Class: any door that mints over a `PlaneConeSection`; the Boolean's carry is a fifth. likely.
2. Q1. `germ_cone_doors.rs:424,503`, `cone_join_lane.rs:1238,1279` spell
   `pad + 1e-9 + 10·ε`, while `common/oracles.rs:437` has `volume_slack`, which
   `sf2b_r2_probes.rs:273,356` use. Two tolerances for one question in one diff; the hand-spelt
   one has an absolute 1e-9 that does not scale with the body. Same class: `quarter_frustum`
   (`germ_cone_doors.rs:335`) beside `whole_cone_wedge` (`sf2b_r2_probes.rs:319`), and
   step-import's `past` (`a_cone_split_along_an_open_conic_reads_back.rs:19`) beside
   `reach_cone_split::past_line`. sure.
3. ★ Q2/Q4. `offset_axial.rs:1998-2013`. The comment argues at length that the corner's side
   "is NOT the face's nappe read a second time, and the two cannot be unified", and the code
   under it now reads `c.nappe` first (`at_its_apex`). The paragraph added below it covers the
   apex, but the claim above it is no longer what the code does, and n1 shows no row tells them
   apart. Class: comments that argue a design the diff then goes around; I would also read
   `offset_axial.rs:688-714` (the nappe as "a consumer obligation"). likely.
4. ★ Q3. `sf2b_r2_probes.rs` `a_reflex_wedge_of_the_whole_cone_is_undecided_at_its_apex_corner`
   pins `Escalated` on a cavity the body says is sound. It is the only row that sees either gate
   change (m3), so the diff's gate rests on a row that must be deleted when the wedge is fixed.
   Class: a pin of a known-wrong answer used as the regression row for something else. sure.
5. Q3. `germ_cone_doors.rs:437-456`
   `a_cap_through_the_apex_moved_off_it_refuses_at_the_corner` asserts only that the refusal is
   not `EdgeSection`. Any other refusal passes, the one the doc describes
   (`VertexDisagreement`, 0.1 apart) or not. Class: `expect_err` + "not the old kind"; the nut's
   `MovedEdgesMeet` row (`cone_join_lane.rs:1293`) does name its kind. sure.
6. Q3. The nut rows (`cone_join_lane.rs:1238,1279`) accept any `volume_pad`. A looser enclosure
   passes more easily, and my prism's shell reads a pad of 9e-6 on 0.46. Class: every
   `<= pad + …` assertion with no ceiling on the pad. likely.
7. Q4. `boolean/join.rs:3430-3435` and its comment at :3462: the doc promises
   `GermSectionOpenConic` for "an open conic the carry refused"; after `pair_section.rs:2810`
   an arc's refusal no longer takes that arm (m4). Stale text or drifted code, I cannot tell
   which was meant. likely.
8. Q5. `replace_face.rs:2059` `marched: bool` and `:5147` `Made::Marched` now also mean an open
   conic's arc. Both docs say so, but `made == Made::Marched` at :5456 reads as a march to
   whoever does not open the enum. Class: a name kept past its meaning; `section_marched` was
   renamed in this same diff, these were not. sure.
9. ★ Q6. The body's cost table (13 tests, 0.04 → 0.12 ms for each edge and line, "about a third
   more halvings") rests on one measurement on a busy machine and has no register and no row;
   `ARC_SPLIT_BUDGET` (`shell.rs:6339`) is computed with those counts ("at most 413" of 1,024).
   Nothing goes red when a later change eats the margin. sure.
10. Q6. The body discloses "the four breaks were run on c6a729da40, before changes 6 and 7".
    Those two are the apex corner and the gate, the ones m2 and m3 find unpinned. The
    disclosure is honest and unscheduled. sure.
11. Q7. `offset_derive.rs:1678,1701`: `continuing_at` holds
    `Result<Result<Option<bool>, SectionVerdict>, Indeterminate>` and keeps the refusal beside
    the gap until `shown_nearest` picks. It works (claim 2); three named states would read. unsure.
12. Q7. `shell.rs:6139-6148`: `wide` is `!matches!(…, Ok(Sign::Zero))`, and its soundness
    argument (leaf reach 2ε inside the joint's widening 2·kε) lives in the comment and in
    `walls_cross`, not in one place that both read. A changed widening would not fail to
    compile or to test. likely.
13. Q8. `offset_axial.rs:2031-2049`: the comment over the single-profile shapes grew a
    parenthesis for the cone's line profile; five shapes in one sentence, no arm named. likely.

## What I executed

- Local, opt-level 1, default ε, one binary (`rprobe`: my 11 families + the author's seven sweep
  suites): head; base sources under my probes; breaks 51–54, 61–66, 13, 21, 31 over both.
- Hosted `probe.yml` on my branch: 52452179609 (sweep, default ε, rows equal to local),
  52454850295 (sweep, ε least), 52458255526 and 52460597239 (topo, unit rows under the breaks).
- References: disc ∩ polygon slice areas integrated by Simpson, and closed forms in Python. My
  reference was wrong three times and the kernel right each time, by a second closed form: a
  tangent slice read as a triangle (fixed), a wedge cap's normal in a mirrored body (16 rows,
  each equal to the opposite move's reference to 5e-10), a bore the kept half does not have (2
  rows, the cone-only form to 5e-8). One construction was mis-posed (two wedges touching along
  a line, 8 rows): its shells equal the two lumps' closed forms; its 4 axial rows I do not count.
- Not executed: topo's and geom-brep's whole suites under any break; circle-profile cap pairs;
  ε = 1e-6; the crossing gate reached through a body (claim 6); the author's per-edge timing;
  clippy, the gates. I opened no other review branch, nothing under `analysis/` or the logs
  named in the brief, and no transcript but my own.
- Files I changed that I did not create, on the review branch only: `crates/sweep/Cargo.toml`,
  `Cargo.lock`, `topo/src/lib.rs` (`rmut`), and the switches in `offset_axial.rs`, `shell.rs`,
  `replace_face.rs`, `offset_derive.rs`, `geom-brep/src/pair_section.rs`, with a runner test in
  `shell.rs` and one in `offset_derive.rs`.

Start 2026-12-29 04:29:49 UTC, end 2026-12-29 06:53:48 UTC.
Tokens (my transcript, each message id once, up to the last message before this file): input 428 output 212118 cache write 1121860 cache read 45205613.
