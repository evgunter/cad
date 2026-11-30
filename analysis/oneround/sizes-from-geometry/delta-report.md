# Delta read: PR 7628, the fix pass R1 to R11

Frozen head `7bd212f895cf1f22998e4471498e58eafdd5049d`; the main it holds is
`83bbe105b6` (its merge base with `origin/main` as I fetched it). First
review: `review-report.md` here, on `fc2bf2d7cf`. Evidence under
`analysis/oneround/sizes-from-geometry/delta-evidence/`; the mutants and the
probes as one patch on the frozen head, `delta-mutants-and-probes.patch`.
No helper agent was used.

**The read was interrupted for six days.** It was sent on 2026-11-24 and cut
about three minutes later by the account's usage limit; it resumed on
2026-11-30 on the tree I had left (my checkout, a worktree at the frozen
head with its test build done, no test yet run). Nothing in this report
was run before the interruption.

## Verdict: APPROVE-WITH-FIXES

Every R item is carried out on the tree, the MAJOR is closed, and nothing
the pass did moves a verdict. What stands between this head and APPROVE is
small and all of one kind: the two survivors the lane left with "I did not
build the pose" are both observable, I built both poses, and each mutant
is red on a row of about twenty lines (m1, m2). A converted read no test
can tell from its halved self is what this unit was reviewed for, so the
two rows are owed. The third fix is a sentence: R2's reach claim is false
for the cone (m3).

## What I executed, and what I only read

Executed on the frozen head (own target directories outside the checkout):

- `cargo nextest run --profile ci -p geom-core -p geom-brep -p topo -p editor-core -p sweep`,
  default ε: **14 141 / 14 141** (2 600 skipped). Judged against the
  lane's "14 141 of 14 141": agrees.
- `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit`: exit 0,
  0 errors (R1 closed).
- `GATE_BASE=83bbe105b6 scripts/run-gates.sh`: exit 0, 68 OK lines (agrees).
  `python3 scripts/work.py lint`: ok. `payload-rung-sweep.py --check`:
  exit 0. `cargo fmt --all -- --check`: clean.
- The recourse rosters of the five crates
  (`--ignore-default-filter -E 'test(/recourse_roster/)'`): 15 of 16 pass;
  `topo::all recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`
  is **red**, and red with the identical message on the merge base
  `83bbe105b6` (N1).
- `cargo test -p mesh --features budget`: all pass (252 + 317, 4 ignored).
- The typed sweep (`Lever::length` deprecated, `cargo check --workspace
  --exclude viewer --lib --bins`): **88** call sites (N2).
- 17 mutants and two reach switches (a panic planted in `partial_wall`,
  in `partial_cone`), each armed alone by an environment switch in one
  build of the frozen head, and three probes (the table under D1). Each
  ran over geom-core, geom-brep and topo (7 938 tests), the mate's two
  over geom-core and editor-core (4 404), the apex ball and the two
  reach switches over all five crates (14 141).

Only read: `demos/`, `benches/`, `tools/` (no file there names
`ExtentBall`, `range_along`, `run_on`, `RuledFaceRegion`,
`min_radius_of_curvature` or `session_box_reach_from`, so the diff cannot
move them; not built). Not run: clippy (the lane's two lines), ε = 1e-6
and 1e-12, step-import, the rest of the slow set.

No mutant is in the frozen head: I read the pass's whole diff against
`fc2bf2d7cf` site by site, and a scan of the unit's added lines for a
multiplier, a forced sign or a NaN finds one hit, a test's midpoint.

## D1. The survivors, re-planted

| mutant | on `fc2bf2d7` | now | where |
|---|---|---|---|
| partial wall's ball halved | survived | **red** | `a_partial_wall_refuses_only_inside_its_ball` |
| partial cone's ball halved | red (2 sweep rows) | red | the cone row too |
| cone ray's stand-off forced Negative | survived | **red** | the cone row |
| wall ray's stand-off forced Negative | unreached | **red** | `a_ray_past_a_partial_walls_ball_crosses_it` |
| link ball × 2 | survived | **red** | `the_links_ball_reaches_its_nearest_wedge` |
| link ball × 0.5 | not planted | red | that row and two older ones |
| link's cleared fan × 2 / × 0.5 | n/a | red / red | `a_cleared_fans_rim_stands_at_the_faces_far_side` |
| census's edge fan × 2 / × 0.5 | n/a | red / red | `an_edge_fan_reaches_the_faces_far_side` |
| `range_along`'s radius halved | n/a | red | its door row only |
| session box's extent halved in the door | n/a | red | the door's row |
| plane slab × 1e-6, pair slab × 1e-6, pair slab the greater | survived | **survive** | 7 938 tests; filed (R5) |
| **plane mate's reach halved at the call** | survived | **survives** 4 404 | **red on my row** (m1) |
| **trimmable cone's apex ball halved** | n/a | **survives** 14 141 | **red on my probe** (m2) |

The fan rows and the link row assert an equality, so each holds both
directions; × 2 is the unsound direction for the link ball (it claims the
wedges fill more than they do) and neither direction is safe for a fan's
rim, which the ledger's two "two-sided" lines say.

## MINOR

**m1. The plane mate's call-site survivor is observable, and the pose is
not the one the lane names.** DEMONSTRATED, sure. The lane: "Pinning that
needs a mate posed at the box's edge, which I did not build." The reach
becomes the arm of the least turn's pole verdict
(`Margin::levered(chord, arm)`, `rigid_motion.rs:2143`), so what shows it
is a mate near its *pole*, wherever it stands. A face chart whose plane's
normal stands `1.5 · escalate / (√3·E)` off the copy's pole (8.7e-12 rad at
the witness band) selects; with the reach halved, at the call or in the
door, the same chart refuses Backwards. The row is in the patch
(`mate::value::sfg_mate_probe::sfg_row`, twenty lines over
`FaceChart::new(..).select(band)`): it passes on the frozen head and is
**red** under both mutants. A scan beside it shows the threshold move by
the factor of two (16 refusals of 60 log-spaced tilts, 18 with the reach
halved). So the site is held by nothing only because no row was written.

**m2. The apex ball's survivor is observable too, and the trimmable
cone's ball has no row at all.** DEMONSTRATED, sure. The lane dropped its
row ("only a near-generator ray would show it, and no row builds one"),
and after that no test names `apex_ball`. I built the ray: on the
`cone_cap` face read through `face_geo` and `ray_crossings`, a ray `δ` off
a generator and 0.3 off the axis. At `δ = 1.93e-9` and `3.09e-9` it reads
`ok`; with the ball halved both read `InBand(Escalated …)`; at
`δ = 1.84e-10` and `2.95e-10` an escalation becomes a graze
(`delta-evidence/probes-no-mutant.txt` against
`probes-apex-ball-halved.txt`, 50 log-spaced `δ`, 4 differ). So one
assertion, "the ray 3e-9 off a generator crosses", holds the ball's
radius from below. The lane's analysis of the door is right (the run
levers the lead rung and a root off the run is still placed); its
conclusion that no row can show it is not. Over the five crates the
halved ball passes all 14 141 tests. I did not commit that assertion as
a row; the probe prints the classes and the two files are the evidence.

**m3. R2's reach claim is false for the cone, in the body and in the new
file's header.** DEMONSTRATED, sure. "No door builds a wall or cone face
whose region the ruled reader cannot read" (the body, R2), and "No door
builds such a face here" (`solid_contain/partial_rows.rs:7`). With a
panic planted in `partial_cone`, two sweep tests fail beside the new row:
`shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows` and
`sf2b_r2_probes::r2_a_conical_wedge_hollows_with_hyperbolic_meridian_edges`.
Both reach it through the public verbs, on a cone face with a hyperbola
or a seam edge. (The same switch in `partial_wall` fails the two new
wall rows and nothing else: no test in the five crates' `ci` profile
builds a `PartialWall` through a door, so for the wall the claim is
consistent with the suite, which is not a proof that no door can.) They are the two tests my first report named as reaching
it, the body's own "Reach" paragraph says so three sections later, and
`sweep/tests/bool2_cone_doors.rs:533` names a third route ("a tilted
split's half"). So
`PartialCone` is live code with two rows through a door, and the reason
given for building the cone row "on a readable face" does not hold for
the cone. It is also why "f64 only, because the cone fixture is f64's" is a gap
and not a reason: the `Interval` lane of a live arm is unread because one
fixture is not generic, where the wall's is.

## NOTE

**N1. The topo recourse roster is red on this head, and on the main it
holds.** DEMONSTRATED, sure. Nine lines (`live.rs:2421`, `join.rs`,
`section_cert.rs`, `census.rs` `meeting_point`, `sheet_apex_rows.rs`,
`ring_path.rs`), identical on `83bbe105b6`
(`delta-evidence/topo-roster-red-head-and-merge-base.txt`). The unit
edits none of those files or functions, and R5(b) adds no decision name.
It is main's; `work/green/` holds rows of its family. The lane did not
run the rosters, so it does not appear in the body.

**N2. The head's total is 88, not 90.** DEMONSTRATED, sure. R9 converted
`link.rs`'s fan and `census.rs`'s, two `Lever::length` calls; the body
(R10, N1) still says "the typed sweep counts 90 at the head". 100 at the
merge base stands.

**N3. `session_box_reach_from` is documented "from above" and is not,
by a rounding.** DEMONSTRATED, sure, and of no consequence I can find.
`3f64.sqrt()` is below √3, and the door's value is below the true
`√3·E + d` by 1.0e-13 to 2.0e-13 m at `d` = 0, 0.3, 10, 123.456 (exact
arithmetic). The caller takes `origin`'s `.upper()` with care and then
adds a constant rounded to nearest. Same bits as before the unit.

**N4. D3: a poison clear stays poison.** DEMONSTRATED, sure. A closed
sector with no wedge and `clear: Some(NaN)` gives `Link::of` a ball of
NaN; `Some(0.7)` and `None` give 0. The finding is closed.

**N5. D5: `Unsupported` is the wrong family for a net that is not
finite, and the arm is dead under the suite.** BY-INSPECTION, likely.
`SectionVerdict::Unsupported` is "the door does not derive this section,
in its own words", a limit of the door; a non-finite control point is a
defect in the data, which this same file's neighbours refuse as
`Unknown::NonFinite` or abort on (`replace_face.rs:6374-6378`). The
carrier `EdgeSection` "aborts until it is split", so nothing reads the
difference today. No test builds such a net (the lane says so), so both
new `return Ok(Err(UNHULLED_NET))` are unreached. I found no body that
built before and would now refuse: the only input that changes arm is a
net with a non-finite point.

**N6. D6.** The apex ball and the old `scale` are two formulas for one
far distance (the hull's far distance; the greatest of each edge cover's),
so they differ by rounding either way and neither is rounded outward at
`f64`; at 6.3e-16 of a window whose reading moves at 1e-10 (m2) "both
directions" is not a finding. Of the bare scalars the lane classed as
geometry I read three (`spline_arc.rs`'s `PieceBall`, a net's ball;
`cell_region.rs:140`, an enclosure's distance from its station;
`chart_singularity.rs:800`, speed times half a span): each is read off
geometry, none is a lever. Agreed.

**N7. D7.** `ExtentBall::range_along` is one statement and
`Reach::range_along`'s ball arm calls it. `principal_radius` gives every
kind the value it had, so no lever got longer; `curvature_lever_arm` now
levers the same table.

**N8. D8.** The two filed rows say what I measured (the slab row quotes
the 24 and 42 reads and the three survivors; the tube row the three
`edge_nurbs` sites and the idealized step). The "what now flows where"
statement is true of the records as they stand, `RuledFaceRegion`'s new
ball included: it is built from the covers the region already read and
has one reader. Four rows are banded and the sector-bounds row carries
`design: true`.

**N9. A row's comment claims a red it does not have.** DEMONSTRATED,
sure. `a_ray_past_a_partial_walls_ball_crosses_it` says "Red against a
ball that does not hold the face"; the halved wall ball is red on the
`face_holds` row only (the ray's hits stand 0.72 from the anchor, inside
half of 1.73).

**N10. A stale name in a row.**
`work/inside/ray-crossings-read-the-selections-lever-as-the-rays-window.md`
still wants the window read through `geom_brep::ExtentBall::run_on`,
which R8 removed. Sure.

## Style

Questions exercised: Q1 (the fix against the trap), Q2, Q3 (by mutant),
Q4, Q5, Q7. Not Q8.

- **Q1, the trap again, smaller.** `ruled_region.rs:221-226`.
  `RuledFaceRegion` now holds `scale` and `apex_ball` side by side: one
  far distance about the apex, computed twice from the same covers by two
  formulas. `unsourced-levers-await-a-source` calls exactly this ("it
  holds the two side by side, paired by whoever builds the record") a
  half-fix and names where it is headed (the record holds the region and
  derives both). Sure of the code; likely as a finding.
- **Q7.** `apex_ball` is an `Option` whose `None` production calls
  `unreachable!` for a cone (`solid_contain.rs:3505`), and the three cone
  fixtures in `ruled_region_rows.rs` build exactly that state. An
  invariant held by convention where the `Ruled::Cone` arm could hold the
  ball. Likely.
- **Q1. Two doors now read "the session box where no geometry is in
  hand" and disagree by √3.** `Lever::session_box()` is `E`;
  `session_box_reach_from(0)` is `√3·E`; `mate/value.rs` uses the first
  at lines 997, 1804, 1898 and 1996 and the second at 1648. Older than
  the unit as numbers; the new door's doc now states the second in the
  first's words. Unsure which is meant.
- **Q2/Q5.** m3's header; N9's comment.
- **Q7.** `min_radius_of_curvature_toward` is back to a wildcard arm
  (`(_, SurfaceSide::Inner)`), so a new surface kind reads
  `principal_radius` unasked, where the first pass's match was
  exhaustive. Taste, unsure.

## Ratings, for the unit as it now stands

- **Idiom and structure: 4.** One home each for the ball's range, the
  net's reach and the radii, and the doors derive the right way; marked
  down for `scale` beside `apex_ball` and the `Option` that is never
  `None` where it is read.
- **Test quality: 4.** Twelve of my seventeen mutants are red on the new rows, in
  both directions where it matters; two converted reads are still told
  from their halves by no committed row, though twenty lines each would
  do it.
- **Doc and comment honesty: 3.** The body is careful about what it did
  not do, and its survivors are stated as survivors; against that, R2's
  claim contradicts the body's own reach paragraph and my first report,
  a total is two out, and a row's comment claims a red it lacks.

## Addendum: the hosted run, and the first review's survivors

A correction to the brief reached me after the report was sent: a hosted
run has concluded on the frozen head (run 45306573317). I read its
check-runs at the job level only
(`gh api repos/evgunter/cad/commits/7bd212f895cf…/check-runs`):
`gate ok`, `lint (fmt, clippy, gates)`, `test (kernel)`, `test (app)`,
`mesh budget meter + certificate falsifier` and `corrupt input` are
success; `demos (tour + wild)`, `tools`, `interval`, the viewer, the
python suite and the STEP export fixtures were **skipped**. I did not read
it at the step level and **took nothing from it**: every result in this
report is from my own runs. Two things it bears on. Clippy, which I did
not run, is green there at the job level. The demos were skipped there
and not built here, so their state rests on my grep alone (no file under
`demos/`, `benches/` or `tools/` names a changed item). The topo roster
red (N1) is not contradicted by the green `test (kernel)`: the rosters
are slow-set rows, which I ran with `--ignore-default-filter`.

The first review's `mutant-summary.txt` lists eight survivors, not six:
the wall ball halved, the cone ray forced Negative, the three slab
mutants, the link ball × 2, the plane mate's extent halved, and M9 (the
partial cone's ball about a boundary point). Seven are re-planted in D1's
table. M9 I did not re-plant: it survives for the reason the author gave
and I agreed with (any ball that holds the face is sound), and the fix
pass does not touch it.
