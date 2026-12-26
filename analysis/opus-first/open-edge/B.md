# Review of PR 10868, "an edge is legal where its faces part" (947b27bf632 against 06016897caa)

## Verdict

**APPROVE-WITH-FIXES.** The rule itself held under everything I threw at it: I found no body with opposed normals that earns `EdgeClass::Open`, and no Open edge whose body failed to embed. What does not hold is claim 8 as worded (a cut across an Open joint, joined again, refuses in most cases, and the test named for it never meets an undecided joint), and one row's "no file is known" (I built one). Neither admits a wrong body; both are refusals. I did not open the PR's hosted runs (the brief forbids it), so I cannot say whether the gate ran on this head.

## Findings

**MAJOR 1. A joint cut across and joined again refuses for most Open joints, and the test named for it runs on a decided crease.** DEMONSTRATED.
- Where: `crates/sweep/tests/a_joint_typed_a_hair_off_tangent_builds.rs:397` (`a_joint_cut_across_and_joined_again_is_one_edge`), and the union behind it.
- The test takes `one(tol)`: one sketch at the coarsest quantum (1e-4). That joint is `Crease(Concave)`, kink about 1.2e-3 rad. Its doc says the join "reads off their carriers where the walls do not say that they cross", but the walls of this body do say so. No test cuts an undecided joint across and joins it.
- I ran the same steps (split at z = 0.2, union of the halves in both orders, tier 3, one edge at the joint) over the PR's own scan (3 l × 5 r × 3 s × 2 turns, quanta ε to 1e-4):

| ε | Open: ok / refused | Crease: ok / refused | Seam: ok / refused |
|---|---|---|---|
| 1e-9 | 10 / 17 | 280 / 6 | 94 / 1 |
| 1e-6 | 14 / 22 | 67 / 7 | 80 / 0 |

- Every Open refusal is `Escalated { decision: Coincidence(SectorSide, Moot) }` from `topo::union`, margin 1e-9 to 6e-9 at ε = 1e-9. The Crease refusals are `Coincidence(Sectors, Moot)`. Example: `l 0.05, r 1.0, s 0.7, turn 0, q 1e-8`.
- Not compared against the merge base (one more build; these bodies mostly did not build there). So this is no regression, but the PR body's "is cut, joined and re-validated beside the joint" is true only beside, and the test's name and doc promise across.

**MAJOR 2. Whether a body with such a joint re-imports depends on the reference direction the file gives its planes.** DEMONSTRATED.
- Where: `crates/step-import/src/build.rs:894` (`shared_row`), through `geom_brep::analytic_shared_row`, which takes a line as a plane's row only along a chart axis.
- Input: the native extrusion of line + arc (l 0.05, r 1.0), exported; then the same text with every `PLANE`'s `AXIS2_PLACEMENT_3D` reference direction turned 0.3 rad about its own axis. Same geometry.

| lean of the line | as exported | planes' frames turned |
|---|---|---|
| 0 | imports | imports |
| 3ε, 5ε, 10ε | imports | refuses: "the file's statements miss each other by at least 3e-9 m (`EdgeOnDescription`)" |
| 1e-5 at ε 1e-9 (a decided corner) | imports | refuses, "past the band" |
| 1e-2 at ε 1e-6 | imports | imports |

- The same at ε = 1e-6. A file of this body written by another kernel has no reason to align its plane frames with the strut, so it refuses.
- `work/importgate/an-imported-under-determined-smooth-join-refuses-not-yet-supported.md:48` says "No file is known to hold one". This file is one.
- Class (BY INSPECTION): `boolean::ops::describe_edges`' `row()` and `swept::rest_by_wedge`'s planes arm rest on the same axis-aligned reading, while the certificate (`certify.rs`, `line_of_planes`) takes a line in two planes by incidence at any direction. The sweeps are safe because they build their own frames; a union's seam between two imported or transformed planes is not obviously so. Not demonstrated there.

**MINOR 3. Stale text about what a cusp and an unmarked edge are.** DEMONSTRATED for the first.
- `crates/topo/README.md:591`: a wedge of zero or a whole turn "is then stored as the `TangentIntersection` that it is". A blade at θ = 0, 0.3ε, 1ε now reads `End(Cusp)` and is stored as `Intersection { Structural(SharedRow) }` (my probe, both ε).
- `crates/topo/src/validate.rs:1112`: `ContactMark::Unmarked` is "mixed samples, or an escalation already reported as its own error". An Open edge at rest is now Unmarked and reports nothing.
- `crates/topo/README.md:563`: "they part at any angle, curvature and width, and nothing more is asked". Something more is asked: the run-on read is levered and can fail to decide, and an edge that reads `Mixed` still refuses (that one has its Not-yet row; the levered read has no mark).

**MINOR 4. A test's doc promises a case its body lacks.** BY INSPECTION. `crates/geom-brep/src/edge_wedge.rs:2186` (`faces_whose_normals_agree_run_on_and_no_others`) names "a plane against a cylinder ... along a circle's turn"; the body has no such pair. My probe A covers it and more (below), and passes.

**NOTE 5. Refusals I met and could not attribute; none compared against the base.**
- Revolving a line leaned 1e-8 or 1e-7 off the axis direction (a cone of that half-angle, l 1, r 5, ε 1e-9): `DescriptionUncertified { Row { Image(MapResidual) } }` at ±1e-8, `VolumeUncomputable` or `Pcurve ... MapResidual` at ±1e-7. The PR's scan has turn 0 or 0.7 only, so no near-cylinder cone is in it.
- Two lines 1ε off collinear (l 1, r 5): the body builds and validates with no strut at the joint, yet lean +1ε reads `Embedding::Refused(Floor ...)` (ε 1e-9) or `Refused(Sliver SelfGap)` (ε 1e-6), and its own export refuses re-import at ±1ε. Line and line, so outside the PR's subject, but it is a body tier 3 passes and the embedding does not.
- Arc into arc revolved (0.05, 1.0), lean ±1e-8: the strut rests with class `None`, verdict `InBand`, and no finding. I take it for the `WedgeRung::Span` early return in `wedge_reading` (not in this diff), whose doc speaks of spline faces; these are two tori. Rung not printed, so unsure.
- A brick face through the strut, square to the unleaned leg: `Coincidence(SectorSide)` for Open and decided joints alike. I read this as the disclosed divider class.

## Claim by claim

1. **Opposed normals never Open: held.** Probe A (unit test in `geom-brep`, since removed): `normals_agree`'s gradient sign against the chart normal for sphere, cylinder, both cone nappes, ring torus outside and inside, apple and lemon spindle; a plane of the same normal runs on in every sense pairing, of opposed normal never. Blades at 9 angles and two ε: cusp, `SliverJoin`, profile refusal or decided crease, never Open. Spline path by inspection only (an unread station answers false).
2. **Embedding beside an Open edge: held.** Every built body with an Open strut read embedded: extrusions of line/convex arc, line/concave arc, arc/arc, S-curve; revolves whole and in part, near and far from the axis (8 Open revolves at ε 1e-9, 24 Open lines at 1e-6). `injective.rs:1490` is the one reader of `facts.class` and treats Open as `None`. I did not build a push revolve whose self-contact sits beside the strut; that case is by inspection.
3. **A line in two planes by incidence: held by inspection.** Check 12 uses the merge's own test; pinned by `two_copies_of_one_plane_are_refused_as_mergeable_and_not_at_their_edge`. See NOTE 5's near-collinear case, which I could not tie to this path.
4. **`edge_join` at a real corner: held by inspection.** Undecided falls to `one_carrier`, which reads the carriers; `Unread` refuses typed. But MAJOR 1: the arm has no end-to-end test, and where it runs it mostly refuses upstream.
5. **`describe_edges`: held by inspection.** The early `continue` hides nothing that tier 3 does not read again; a `Mixed` seam then surfaces as a tier-3 finding rather than `DescribeRefusal::Mixed`.
6. **Import's `shared_row`: held.** It is reached only where `analytic_pair` refused, and the printed curve must certify on both walls at the run's ε. MAJOR 2 is the opposite fault: the row is not taken where it should be.
7. **Readers of `Intersection`/undecided: held, with a limit.** `splitting/finish.rs:2807` is on the list and right. On neither list and harmless as read: `merge_faces_kept_rows.rs:49`, `boolean/join.rs`, `policy_lane.rs`. I searched by the enum's names; a reader that infers "corner" from another shape would have escaped me.
8. **Every typed joint builds, validates, is cut, joined, exported: falsified in part.** Builds, validates, embeds, exports and re-imports held on the scan and on my leaned sketches at ε 1e-9 and 1e-6. Cut across and joined again: MAJOR 1. Least ε not run.
9. **Docs say what the code does: falsified in part.** MINOR 3, MINOR 4, and the import row in MAJOR 2. `python3 scripts/work.py lint` passes.

## Deviations from the row's steps

- Reported in the PR: step 5 left to PR 10099; split seams keep `TangentIntersection`; the divider class; spindle rows; `Mixed` edges.
- Unreported: the cut-across test's coverage (MAJOR 1); the frame dependence of the row (MAJOR 2); `row_on_its_walls` quietly restating a row as a witness inside the attach doors (Style 3).

## Style

Questions exercised: Q1 (one fact, one place), Q3 (fail-loud), Q4 (names), Q5 (tests say what they test), Q7 (duplication), Q8 (comments). Not exercised: Q2, Q6.

1. **(matters most) "Undecided" is defined three ways.** `crates/topo/src/edge_wedge.rs:223` (`edge_at_rest`: `InBand` with rung other than `Span`, or `Mixed(Contrary{..})`); the test helper at `crates/sweep/tests/a_joint_typed_a_hair_off_tangent_builds.rs:507` (any `InBand`, or `Contrary`); and the blend's recourse, which singles out `Contrary { crossing: true }`. The three agree on the bodies tested and differ on a `Span` rung. A reader cannot tell which is the rule. Class: the predicate has no single home. Confidence: sure.
2. **(matters most) "Two planes" and "a stored shared row" are each re-spelled per crate.** The plane pair at `crates/geom-brep/src/certify.rs` (`line_of_planes`), `crates/sweep/src/swept.rs:1290` (inside `rest_by_wedge`), `crates/step-import/src/adopt.rs`, `crates/step-import/src/build.rs:894`, `crates/topo/src/boolean/edge_join.rs:743` area. The `Intersection { selector: Structural(_) }` match at `crates/topo/src/boolean/ops.rs:4128`, `crates/topo/src/edge_wedge.rs:298`, `crates/geom-brep/src/row_contact.rs:74`, and at least seven test helpers. MAJOR 2 is what this costs: one of the copies asks a narrower question than the others. Confidence: sure.
3. **(matters most) `row_on_its_walls` re-describes without saying so.** `crates/geom-brep/src/row_contact.rs:74`, called at `crates/topo/src/attach.rs:400`, `:978` and `crates/topo/src/euler.rs:4169`. A row that no longer holds on its walls comes back as a witness, with no finding. DESIGN gives re-describing one door and asks for loud failure; this is a second, silent one. Confidence: likely (I did not find a caller that depends on the silence).
4. **Four copies of the reader door.** `#[expect(clippy::disallowed_methods)]` with the same detached/`splice_superseded` shape in `edge_at_rest` (`crates/topo/src/edge_wedge.rs:223`), `edge_faces_run_on` (`:266`), `joinable` (`crates/topo/src/boolean/edge_join.rs:743`), `rest_by_wedge` (`crates/sweep/src/swept.rs:1290`). Each carries its own justification. Confidence: sure.
5. **`agrees_over` is `covers`' halving again.** `crates/geom-brep/src/edge_wedge.rs:1350`; its own doc says "halved, as `covers`' is". Confidence: sure.
6. **`rest_by_wedge` holds two mechanisms.** `crates/sweep/src/swept.rs:1290`: planes take the row only where the wedge is undecided and the faces run on; other walls take it wherever the faces run on, with no wedge read. The comment that reconciles them is long, and the result is that a decided tangent strut is stored differently by wall kind. Confidence: likely.
7. **A recourse that reads oddly for half its callers.** `FILLET3_WEDGE_RECOURSE` ("make the edge's faces meet exactly tangent, or turn it more") is also shown for a blade, where the faces cannot be made tangent in that sense. Confidence: unsure.
8. **A behaviour change carried in a match arm.** `crates/topo/src/loop_joints.rs`, `(_, End) => Cusp`: an edge that stores no tangency now reads a cusp from the wedge. The PR body names it as a fix; the arm has no comment saying which stored forms reach it. Confidence: likely.

## Rubric

- **Idiom and structure: 3.** The core (`normals_agree`, `edge_at_rest`) is tight and conservative. Around it, one predicate is spelled in five places and one of them is wrong for a turned frame.
- **Test quality: 3.** The scan is a real scan, and the blade and plane-copy pins are the right adversaries. But the one test of the join's new arm runs on a decided crease, and the cut planes in `worked` are turned 0.2 rad, which steps round the refusals rather than pinning them.
- **Doc and comment honesty: 3.** The PR body's "what still refuses" is candid and mostly complete. Three sentences in the tree and one row now say what the code no longer does.

## What I ran, and what I did not

Ran, all through the build slot with `env.sh` sourced:
- `python3 scripts/work.py lint`: ok.
- Probe A: one unit test in `geom-brep` (`edge_wedge` tests), passed.
- Probe B, public API from `step-import`'s test crate, ε 1e-9 and 1e-6: 110 extrusions and 330 revolves of five sketch kinds with the first leg leaned 0 to 1e4 ε, each validated, embedded, cut by bricks and a cylinder in both operand orders, split and rejoined, exported and re-imported; 11 blades; the turned-frame files.
- Probe C: the PR's scan with the cut-across-and-rejoin steps, ε 1e-9 and 1e-6.
- Sources: `<private dir>/zz_probe.rs`, `<private dir>/probeA.patch`; logs `probeA.log`, `probeB.log`, `probeC.log`, `probeD-1e-6.log` in the same directory.

Did not get to:
- The least ε. Any run of the PR's own tests (I read them; I did not re-run its 1669).
- The merge base, for anything. Every "refuses" above is on the head alone.
- The spline path of `runs_on` by experiment; a push revolve with self-contact beside the strut; a union seam between planes with turned frames.
- The PR's hosted runs, comments and commit list, as the brief requires.

The worktree is clean at 947b27bf632 and the target directory is deleted. I saw nothing of another reviewer's lane; the build slot's status lines showed other process ids and nothing more.
