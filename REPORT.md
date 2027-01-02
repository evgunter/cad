# Review H: a thread's crest and root are cylinders (PR 12428)

Frozen head `17bc5d88db58008756a6432c2c5abf9243da63c6`, unit
`git diff e5ff1672a73..17bc5d88db5`. Probes: `crates/sweep/probes/` on this
branch (`crest.rs` is mine; `unit.rs` includes the unit's four screw suites
alone, for mutants). Nothing of the unit was changed.

## Verdict

**APPROVE-WITH-FIXES.** No wrong body, no wrong containment answer and no
bracket that misses its value turned up in anything I ran. What needs a fix
or a disclosure before merge is M1: the headline bolt joins only with the
thread as the first operand, and refuses as a *kernel defect* the other way
round.

The hosted gate has not run on this head, and I did not run the workspace's
suites; the verdict rests on my own runs listed at the end.

## Findings

### MAJOR

**M1. `union(shank, thread)` refuses as a kernel defect; only
`union(thread, shank)` joins.** DEMONSTRATED.
`crates/sweep/tests/a_threads_crest_is_a_cylinder.rs:80` (every bolt test
joins `topo::union(thread, shank, ..)`; none tries the other order).
- Pose: M6 x 1, upright and leaning, both hands, 2.0 and 1.3 turns, a bar of
  the crest's radius 2 mm long on the far end or on the near end.
  `union(thread, bar)` builds and holds the closed form in 8 of 8.
  `union(bar, thread)` refuses in 8 of 8, at 1e-9 and again at 1.37e-12:
  "a face the Boolean decided one carrier with its partner does not certify
  on the record they were left on: edge 11v3's description does not certify:
  a Nurbs described surface, or a Nurbs carrier whose description names no
  surface, cannot be certified in this build … There is no way through: this
  is a kernel defect; report it". The same in 12 of 12 scenes of four thread
  shapes and three poses (`p1_bolts…`, "shank under").
- For whom: anyone who writes the bolt as head, then shank, then thread. The
  refusal gives no recourse and names itself a defect.
- On main both orders refuse typed (`ScrewStand`, with a recourse), so no
  body is lost; but the unit's claim "a shank as wide as the thread now joins
  its end" is true in one order only, no row says so, and no test can see it.
  SILENT.

### MINOR

**m1. The vertex refusal reads the face's plane, and not the face.**
DEMONSTRATED against main. `crates/topo/src/boolean/reduce.rs:1184-1200`,
`:1920`.
- Pose: M6 x 1, 2 turns, and a washer 0.4 mm thick with a clearance hole of
  radius 4 mm about it, so that it is a millimetre from the thread
  everywhere, its top face 3 or 7 tolerances from the height 0.4512137 of a
  pitch. Union either way, subtract and intersect: main answers all 32 (two
  solids, one solid, empty); the head refuses 16 of 32 as
  `ThreadVertexOnFace`, at 1e-9 and at 1e-6. A block 20 mm away builds, so
  it is only the bounding boxes that save a far body.
- The PR's loss table counts one cutting height. A partner with several
  plane faces, none of which touches the thread, loses once for each, so the
  share lost in an assembly is above the table's. The lever's advice (move
  the face) does clear it.

**m2. At 1e-6 the bolt is not made at all, and the row says three
tolerances.** DEMONSTRATED. `a_threads_crest_is_a_cylinder.rs:75-95`
(`shanked` requires the refusal at ε ≥ 1e-7);
`work/newverbs/a-side-along-the-axis-draws-a-cylinder.md:33-35` ("at three
tolerances, with its mesh and its STEP file"). A bar of the crest's radius on
either end, in either order, refuses in 16 of 16 at 1e-6 (`ScrewStand`
undecided, margin about -1.4e-6). The PR body's headline is not qualified;
only the helper's doc comment says it. No bolt test writes a STEP file.

**m3. In a turned sketch the choice of a cylinder goes by how the products
round.** DEMONSTRATED. `crates/sweep/src/screw.rs:799-806`.
- Axis direction `(1, 1)`, the M6 section written as `((h+r)/√2, (h−r)/√2)`:
  the crest is a cylinder (radius 0.0030000000000000005) and the root of the
  same thread is a fit. Axis `(0.6, 0.8)`: neither. Axis `(0, d)` for any
  `d`, or along `x`, or moved to `x = 0.1`: both.
- Nothing nearly parallel was called a cylinder in anything I tried (an ulp's
  lean keeps its fit). But "exactly where the author's numbers say so" is met
  only where the axis lies along a sketch axis: at `f64` a written number and
  a computed one are the same kind of point. One thread with a cylinder crest
  and a fitted root then loses half its bolts.

**m4. A name saved before this change for the edge beside a crest vanishes,
with no offers, and the PR does not say so.** BY-INSPECTION (helper read,
spot-checked). `crates/editor-core/src/names/emit_sweep.rs:540-581`,
`names/role.rs:565-574`. The bare `[LateralEdge(corner)]` is no longer a row
beside a cylinder; it resolves to `ResolveError::Vanished` (typed, as the
claim asks), but `edge_line` pops only `Fragment`, so the `SubArc` pieces are
not offered. A pattern on `[LateralEdge]` now yields every piece. A piece is
named by one ordinal `SubArc(q)`, and not "by its turn and half" as the PR
body says. No test resolves an old name.

**m5. Surviving mutants: the pad, its charge, and the reading at a face's
edge are pinned by no test** (claim 11, below).

### NOTE

- **n1. Past the carrier's knots the new length is no bound.** DEMONSTRATED
  on a word-for-word copy at `f64` (`quad_lane.rs:2265-2272`): a cubic on
  `[0, 3]`, stretch `[2.5, 3.5]`: bound 7.01, walked 9.00. Main's whole
  polygon (9.40) covered that one and not `[2.9, 6]`, so neither is a bound
  there; the unit only fails sooner. I found no edge whose parameters leave
  its carrier's domain.
- **n2. The comment on the loosened limit understates the pad.**
  `sections_swept_along_a_screw.rs:179-186` says 0.27 of a tolerance over
  the area "at the most of these". I measured 0.55 (M6, 20 turns, 1e-9) and
  9.3 (M12, 7.3 turns, 1.37e-12). The assertion still passes there through
  its `1e-6 * want` term.
- **n3. The table's `k/n` row** is within 1.3 points of my count over the
  distinct fractions (16.7, 13.9, 12.2, 10.6, 8.3, 7.2, 7.2, 6.1, 5.0, 3.9,
  3.3, 2.8 %); the two rows of steps reproduce exactly.
- **n4. Main's own** (not the unit's): main's volume bracket of a bare M6 of
  1 and 2.7 turns at 1e-9 misses the ideal thread's volume by 1e-9 of it
  (it brackets the fitted body). The head's holds it.
- **n5. The dispatcher's "several starts"**: the sweep has no starts
  parameter, so that part of claims 1 and 9 has nothing to try.

## The claims

1. **No wrong body: held, with M1.** 204 bodies at 1e-9 and 192 at 1e-6 of
   four thread shapes (M6, M3, M12, and one with unequal flanks), three poses
   (upright, leaning, and far from the origin), both hands, 1 to 3 turns:
   bare, shank and head, root-radius shank, shanks 2 and 50 µm wider and
   thinner, plane cuts, a nut, turned down to three radii. Each that built
   passed tier 3, one solid, my own volume (an integral of the profile, not
   the suite's Pappus form), a closed mesh and a STEP string. None wrong. Not
   reached: bolts of twenty turns (only the unit's own tests, green at 1e-9),
   a die, 1.37e-12 beyond the shank scenes.
2. **A wall is a cylinder exactly where the numbers say: broken in part**
   (m3). Held for: axis moved, scaled, reversed and along `x`; an ulp's lean;
   two cylinders parted by a step of 0.1 µm and 10 µm (both built, tier 3);
   a square thread; a crest of 0.9 of the pitch; 20 left-hand turns; a lead
   of 6 mm; 0.05 of a turn. Two sides in one line and a step under the
   tolerance cannot be drawn: the sketch refuses the outline first.
3. **A point near a cylinder face: held.** 20,280 points near the crest and
   root of three threads (up to 6.2 turns, one far from the origin) at 1e-9
   against the closed form: on the face at 0 and ±0.4 tolerances `OnBoundary`,
   at ±1.5 to ±8 undecided, at ±30 and ±300 right; off the face (15,808
   points, every offset) always the right side, never undecided. Beside a
   crest's edge, 840 points: within 3 tolerances of the edge undecided or on,
   30 past it right. Half cylinder, boss, blind and through bore, 1,484
   points at each of three tolerances: none wrong. The boolean that asks is
   covered only through claim 1's bodies.
4. **The edge is a helix within what is claimed: held for the volume.** 16
   bare threads to 20 turns at 1e-9 and 1e-6, 12 at 1.37e-12: every bracket
   holds my value, which sits at its middle. The area is one number with no
   bracket that I could read; it is 2e-8 above mine, as on main. That the pad
   is charged to every reader is **not pinned**: with the pad and the
   ribbon's charge both removed every bracket still held, four times
   narrower, and every unit test passed.
5. **The length bound: held inside the domain.** 18,626 stretches of 400
   random splines, degree 1 to 5, repeated knots, half of them rational, ends
   on knots, on repeated knots, an ulp inside them, run backwards: the worst
   walked length over the bound is 1 + 4e-14 (my sum is not rounded up; the
   unit's is). Past the knots: n1. At an interval scalar: not run.
6. **A cut near a vertex builds or refuses with a move that clears: held.**
   At each of 1e-9, 1e-6 and 1.37e-12: 288 cuts built and right, both hands,
   two vertices, offsets 0 to 12 tolerances either side. It builds at 0 and
   from 10.6 out and refuses from 0.3 to 10.4 (the on-vertex band is 0.05 of
   a tolerance); every refusal, moved either way by three times the band's
   larger number, built right. Its reach is m1.
7. **Nothing served is lost but for that band: held on my scenes.** Head
   against main, scene by scene: at 1e-9, 0 lost, 24 gained (the shanks) and
   their heads; at 1e-6, 0 lost, 116 refused on both, 9 that main builds and
   cannot measure. The washer (m1) is the band, reaching further than the
   table counts. Not reached: 1.37e-12 against main; bodies with other
   spline edges against main.
8. **The loosened limit: it bites little.** `measures` still asserts that
   the bracket holds the value, so a wrong volume outside its bracket fails.
   The width it allows is `1e-6·V + by + 0.3·ε·A`: at 1e-6 that is 15 to 50
   times what I measured (0.006 to 0.04 of `ε·A`), at 1e-9 about three
   times. For a document: the half width is 3e-7 of the volume at 1e-9,
   where main's is about 1e-9, and 2e-5 to 7e-5 at 1e-6. The suites' pinned
   resolution was met at every tolerance to 20 turns; a document's default
   was not tried.
9. **Names: held as to "refuses typed", with m4.** By inspection: hand and
   climb do not enter the names; on growing, piece `q` keeps its start but
   the last piece of the shorter thread keeps its name and changes its
   extent; on shrinking the higher pieces vanish with no offers. The growth
   test checks only that the names are a subset.
10. **The table of reds: held.** The unit's four screw suites at the frozen
    head: 76 of 76 at 1e-9 and 76 of 76 at 1e-6, so the two causes are mended
    and nothing else of these suites is red. 1.37e-12: not run; the other
    crates' suites: not run.
11. **The tests can fail: five killed, four survive.**
    - Killed: two sides in a line made cylinders (`rounds`); the last
      piece's quarter-turn rule; the second vertex check in `examine_pair`
      removed; `PAST_THE_BAND` 1.05 → 1.0; `near` without the rise.
    - **Survive** the crest and sections suites at 1e-9:
      (a) the pad dropped, `helix_edge.rs:79` `env + strays` → `env`;
      (b) its charge dropped, `quad_lane.rs:845`;
      (c) `solid_contain.rs:2974-2976`, a foot on the face's boundary
      (`None`) read as off the face;
      (d) the length bound without the `degree` controls before the first
      span (`quad_lane.rs:2270`). Topo's own row
      `a_stretch_of_a_spline_is_charged_its_own_length` may kill (d); I did
      not build topo's unit tests.
12. **Bearing a stated helix: most of the boolean's and the names' part
    comes out again.** By inspection. Out: `ScrewSeam::ByHalfTurns`,
    `FIRST_CUT`, `half_turns`, `cut_at`; `Coincide::ThreadVertexOnFace`,
    `VertexFaceRead::AlongThread`, `a_threads_vertex_is_told` and its lever
    (public refusal text); the `SubArc`/`SubArcJoint` names, which is a
    second break of saved names in the other direction; the loss table; the
    tests on 0.451. Reworked: `of_helix` keeps its closed form and loses its
    pad, `ScrewNet::helix`, the `0.3·ε·A` allowance. Stays: `Stood::round`,
    the cylinder faces and rim arcs, `Carrier::held`, the length bound.

## Deviations

- Bolt in one operand order only (M1): SILENT.
- Bolt refused at 1e-6 against the row's "three tolerances"; no STEP in a
  bolt test (m2): disclosed in a test helper only.
- "At 20 turns the default volume of a document and of Python is met": no
  document or Python test in the diff. SILENT.
- Saved names beside a crest vanish; "turn and half" (m4): SILENT.
- Two sides in one line stay fits: disclosed (row, code, PR); no row
  schedules it and `[sweep.screw]` has no *Not yet* for it.
- The README's sentence on fits: disclosed and left to Ev.
- The PR says main at `e5ff1672a73` is merged in; the merge's second parent
  is the bot's STATUS render on top of it. Harmless.
- `work/finethread/at-1e-6-twenty-turns-…md` still says its four tests are
  pinned red; the unit took the pin off. Stale row.

## Scores

- **Idiom and structure: 3.** The sweep's part is clean and small. The
  boolean recognises a sweep's cut by "any 2-valent vertex beside a screw
  face", a third spelling of one fact; `Carrier::held` serves two of the
  face kinds.
- **Test quality: 3.** The vertex band and the choice of a side are pinned
  well (five mutants killed). The pad, the operand order, the 1e-6 bolt and
  the count of cylinder faces are not.
- **Honesty of docs and comments: 3.** The rows and the loss table are
  candid and the table reproduces. The headline is wider than what is
  served (M1, m2), and two measured numbers in comments do not hold outside
  the scenes they were taken on (n2).

## Style

Exercised: Q1 to Q8. The reading was done by a helper inside my own session
on the frozen diff, and I checked the items marked ✓ against the tree or a
run. **The four that matter most are S1, S2, S3, S4.**

- **S1 ✓ `crates/topo/src/solid_contain.rs:2947-2984`, `:3004-3036`.**
  `Carrier::held` is used by the plane and the cylinder arms only. The
  elliptic cylinder, cone, sphere and torus arms still escalate whenever the
  point is in band of the carrier, however far from the face. A second
  version that did not replace the first. *sure.* Class: every trimmed
  curved arm of `face_holds`.
- **S2 `crates/geom/src/surfaces/screw_fit/stand.rs:403-424`.**
  `ScrewNet::helix` rebuilds the certificate's stray by hand ("As the
  certificate has it"), without `section_sup`; a new term there would not
  reach it, and nothing calls `helix` or `of_helix` in a test. With the
  surviving pad mutant, this bound is unguarded. *sure.*
- **S3 ✓ `crates/topo/src/boolean/reduce.rs:1224-1234`.** "A vertex that
  parts a thread's edge" is any vertex of two edges beside a screw face. The
  lever then says "one every half turn", which is the sweep's choice written
  as a string in a lower crate. Three recognisers of one fact (this,
  `helix_edge`'s, `ScrewSeam`). *likely.*
- **S4 ✓ `a_threads_crest_is_a_cylinder.rs:434-480`.** At 1, 3, 5 and 10
  tolerances both outcomes pass; nothing asserts that a refusal ever
  happens, and no test moves by the lever's advice and tries again (I did:
  it clears). *sure.*
- S5 ✓ One number in six places and two units: `FIRST_CUT = 0.902_427_4`
  (`screw.rs:1572`), `0.451_213_7` and `1.451_213_7` in the sweep's tests,
  `451, 951` in the document's, "0.451" in prose. *sure.*
- S6 `screw.rs:1562-1572`. The scan beside `FIRST_CUT` (2.3, 2.7, 8.3 %) is
  re-taken by nothing, and it fixes stable names. *sure.*
- S7 ✓ `screw_walls_turned_and_bored.rs` and `screw_walls_cut_square.rs:151`,
  `:222`. The census of screw walls went from 3, 4 or 5 by scene to 2 nearly
  everywhere, and nothing counts the cylinder faces that took their place;
  `states_its_walls` skips every edge with no fitted face. A cut that loses
  or doubles a crest changes no count. *sure.*
- S8 `screw.rs:1579-1591`. `half_turns` reads `structure_ends().map_or(0.0,
  …)` three times. A pitch with no ends gives `each = 0` and a `take_while`
  over `(0..)` that never ends. Cannot fire at `f64`; the sweep also runs at
  other scalars. *unsure.* The same `map_or(0.0, …)` at `reduce.rs:1194`.
- S9 `screw.rs:206`, `:809`, `:814`. `ScrewRead::SideRuns` has question text
  that can reach no one: its only `ask` ends in `.ok()?`, and so does the
  radius. A side that is exactly along the axis and whose turn the band
  cannot sign silently stays a fit, in a fail-loud kernel. *likely.*
- S10 `screw.rs:1481-1490`, `:1696`. Two invariants held by a comment: that
  no two cylinders are neighbours, and that a joint is never in pieces
  (`strut.edges().first()` would drop the rest). *likely.*
- S11 ✓ `screw.rs:169-176`. "The last … is from a quarter to three quarters
  of a turn long" is false for a seam of one piece (0.2 and 0.7 of a turn in
  the unit's own test). *sure.*
- S12 `sections_swept_along_a_screw.rs:449-467`. "No more questions" became
  `eleven <= 11 * one` under the old name. *sure.*
- S13 `a_threads_crest_is_a_cylinder.rs:288-322`. "As close as a short
  one's" is `long <= 6.0 * short`. *likely.*
- S14 `sections_swept_along_a_screw.rs:389-414`. The doc says a point on the
  crest "is on the boundary"; the assertion is only that it is not an error.
  *sure.*
- S15 `reduce.rs:1195-1199`. A `Band` rebuilt for another question, whose
  smaller number (0.053 of a tolerance) is then printed to the user as "that
  band". *likely.*
- S16 `screw.rs:1083-1100`, `:1208-1216`. A cylinder's wall is still fitted
  and certified and its slot dropped. *likely.*
- S17 `pcurve_cache.rs:4473-4478`. NaN as "not computed" in `PieceHull`; the
  new range has one value in every test (the whole). *likely.*
- S18 `crates/sweep/README.md:552-554`, `screw.rs:31-36`. "A wall keeps what
  is known of its screw through every cut" and "each segment is one wall,
  fitted": a crest is now a bare cylinder with no screw. Stale, or something
  meant to hold was dropped; I could not tell. *likely.*
- S19 `names/words.rs:1268`. A half turn of a helix is spoken as "sub-arc N
  of …". *likely.*
- S20 Three new rows are linked from no page
  (`two-threads-on-one-helix…`, `a-crest-in-two-halves…`,
  `a-threads-mesh…`). *sure.*
- S21 Tuple-typed parameters throughout the new signatures
  (`helix_edge.rs:31-39`, `quad_lane.rs:875-880`, `pcurve_cache.rs:4418`).
  *sure.*
- S22 `gap_end_lever_rows.rs:106`. A `panic!` arm that exists for
  exhaustiveness. *sure.*

## What I ran

All on one 4-core machine at opt 1, `f64`, memory limited to 9.5 GB.

| probe (`crates/sweep/probes/crest.rs`) | 1e-9 | 1e-6 | 1.37e-12 |
|---|---|---|---|
| `p1_bolts…` (204 bodies), head and main | both | both | no |
| `p1_a_shank_on_either_end…` (20 joins), head; main at 1e-9 | yes | yes | yes |
| `p2_which_sides_are_cylinders` (23 sections) | yes | no | no |
| `p3_points_near_a_threads_cylinders` (20,280 points) | yes | no | no |
| `p3_points_beside_a_crests_edge` (840) | yes | no | no |
| `p3_points_near_other_cylinders` (1,484) | yes | yes | yes |
| `p4_the_brackets_of_bare_threads` (16), head; main at 1e-9; pad removed at 1e-9 | yes | yes | 12 |
| `p5_the_length_bound…` (18,626 stretches) | tolerance-free | | |
| `p6_a_plane_near_a_vertex…` (288 cuts and the moves) | yes | yes | yes |
| `p6_a_clearance_washer…` (32), head and main | both | both | no |
| `p6_a_face_whose_plane_passes_a_vertex_far_from_it` | yes | no | no |

- The unit's four screw suites (76 tests) at the head: 76 of 76 at 1e-9.
  76 of 76 at 1e-6 too.
- Nine mutants in three builds, each against the crest suite (9 tests) and
  the sections suite less its long rows (27 tests) at 1e-9.
- The merge base `e5ff1672a73` built in a worktree of its own for the
  comparisons.

Not run: the workspace's suites, clippy, the hosted gate (it has not run on
this head); topo's, geom-brep's and editor-core's own tests, so the
document's diameter test and the STEP round trip are still unrun by anyone;
the interval and `Sym` scalars; a die and a tap of twenty turns of my own;
release-build timings (the 240 s rows were not timed against main);
1.37e-12 against main.

I read nothing of the other reviewer's: no other `newverbs/review-crest-*`
branch, no other session, nothing under `analysis/`. The two helpers that
read for me were my own, read-only, in this checkout.

## Times

Started 2027-01-02 04:34 UTC. Reported 2027-01-02 06:34 UTC. No queue: the machine
was mine. About 22 minutes went to a build of the aggregated `sweep` test
binary that I stopped in favour of the two small targets.
