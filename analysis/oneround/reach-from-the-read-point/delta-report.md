# Delta read: PR 7661, the fix pass X1 to X10, at `3d6aa98822`

Frozen head `3d6aa98822625a79a92f8e16cd2520b727895c66`; its main parent
`812374b83a` (the merge base, called "the base" below). My earlier review
was `4024d8ae0`. My worktree was as I left it. I rebuilt in fresh target
directories, outside the checkout, for the head and the base.

The probes, the mutant harness and the differential instrument are in
`analysis/oneround/reach-from-the-read-point/delta/` on this branch, at
commit `b3f61ddfb6`. They are written against the head and the base, which
this branch does not hold, so they are kept as files, not as tests in this
tree.

No helpers were used.

## Verdict: APPROVE-WITH-FIXES

No MAJOR. **G1: I found no valid STEP file that the base imports and the
head refuses**, and the head's mechanisms give no path to one short of a
threshold tie (below). The fix pass carries out X1 to X10, with these
exceptions:

- Poison is still served as a graze when the poison is the sine rather than
  the reach (MINOR-1).
- X4's actual change, `rooted`'s `span_on`, is pinned by no row (MINOR-2).
- X2's one production consumer is reachable by a test and has no row; I
  built a pose that moves its marks (MINOR-3).
- The trace arc's too-long direction is unpinned (MINOR-4).

## What I executed, and what I only read

EXECUTED:
- **Mutants:** 14 on the head, each run against topo's trace, `offset_derive`
  and probe tests, or step-import's `build::tests`; one of them (M2m) run a
  second time once my probes assert.
- **Probes:** 7 of my own, on the head, and three of them on the base.
- **My differential instrument** over the `ci` profile of geom-brep, topo,
  step-import, sweep and editor-core at the default ε: 13 656 tests. That is
  the lane's 13 649 plus my 7. 13 655 pass; the one red is my own
  cone-apex probe (MINOR-1).
- `scripts/ci-filter.py --base 812374b83a`.
- **On the base:**
  - topo's `recourse_roster` and test-utils' `predicate_name_coverage`;
  - sweep's prism-corner row at 1e-12;
  - mesh's `a_loops_edges_read_simple_knots_at_every_scale` (release,
    `budget`): still running at 900 s, when I stopped it.

NOT EXECUTED:
- clippy with the census, ruff and the doc gate;
- the 1e-6 and 1e-12 workspace runs;
- the slow sets;
- the python suite;
- k-lint, which the change filter also selects.

Also EXECUTED on the head:
- the cheap lint steps: `cargo fmt --all --check` clean; `work.py lint` ok;
  `GATE_BASE=812374b83a scripts/run-gates.sh` with 70 gates OK, matching the
  lane;
- the `ci` profile of mesh, pncad, step-export, stl and verbs, the crates the
  change filter adds beyond the lane's five: 670 tests, all pass.

READ ONLY: G5, G6's merge resolutions, G8's docs and rows, and the
value-sweep of main's merged-in commits.

## G1: the import's admissions

**What the head can do that the base did not**, read in `rooted`, `span_on`
and `analytic_root`:

- **A refusal (escalation) needs either:**
  - (a) a reach that is no number, which only an exact kind's poisoned cover
    gives, since an inexact kind reads its samples from below and the cover
    is not consulted; or
  - (b) the line × plane closed form reading in band where the base decided.
- **(b) needs the head's arm and the base's to fall on opposite sides of a
  threshold.** The vertex is at an end of its edge, so the head's arm on a
  line is the chosen span's chord. The base's was the printed edge's
  `edge_extent_inf`, which for a printed line is the same chord to within
  file tolerance. So (b) is a threshold tie, as the lane says.
- **The Newton serves every non-Positive reading as a graze**, which becomes
  `Unfixed` and then a footed vertex. That is an admission, never a refusal.
- **`rooted` keeps its first escalation** and refuses only if no other face
  or edge roots the vertex. This is unchanged from the base.

**Demonstrated move, not a refusal** (`review_probe_g1_ellipse_vertex_root`,
run in both trees):
- The pose: an ellipse edge of semi-axes 2 and 1, from its minor vertex over
  1.9 turns, against a plane through that vertex tilted `s = 3·10⁻⁹`. The
  whole arc stands within `6·10⁻⁹` of the plane. Its D is 4 and its reach
  from the vertex about 2.31.
- **The base roots the vertex** (`Ok(Point3(0, 1, 0))`): its `edge_extent_inf`
  reads `1.2·10⁻⁸`, Positive.
- **The head serves a graze** (`Graze { sine: 3e-9 }`), so the vertex is
  footed.
- The head is right: the base claimed a transversal root on an edge that
  lies within the band of the face over its whole length.

**The converse case the lane claims as a gain** (its row: a printed spline
bulging 1.5 off the chosen line):
- The head's graze is right of the chosen line. Over `[−1, 1]` the line
  stands within `0.8·10⁻⁹` of the plane: a Zero at an exact reach.
- But a printed edge 1.5 off the line its faces meet in is not a valid
  file. So the base's refusal there was right for a reason this site does
  not read. The row demonstrates the lever, not an admission a valid file
  gains. likely.

**The fallback** (`span_on` returns `None`, so the head reads the printed
edge):
- Taken in **0 of 22 766** `root_on` calls in the `ci` set (my instrument),
  so it is unexercised.
- Where it is taken on a printed spline, the closed form serves a Zero read at
  the samples' reach, the bound from below, while the Zero is acted on (a
  graze becomes a footed vertex).
- Placement only, low stakes. NOTE, BY-INSPECTION, likely.

## MINOR

**MINOR-1. Poison is still served as a decided graze when it is the sine.**
DEMONSTRATED, sure for `root_along`; unsure that `replace_face` reaches it.
- Four of my probes plant poison in the reach:
  - `probe_g2_line_infinite_span`;
  - `probe_g2_circle_infinite_span`;
  - `probe_g2_circle_nan_seed`;
  - `probe_g2_circle_nan_span`.

  All four escalate, so X3/X4's claim holds for the reach.
- **A Newton iterate at a cone's apex** has a vanishing gradient, so its sine
  is 0/0 while its reach is finite. `transversal` maps `(Err, finite)` to
  `Ok(false)`, and `root_along` returns `Ok(Err(Graze { sine: NaN }))`
  (`probe_g2_line_through_a_cone_apex`, **red on the head**).
- `replace_face::solve_corners` pushes any `Graze` to `grazed` and stands the
  corner on its other candidates, a decision. Step-import maps a NaN sine to
  `Unsupported`, so the import is safe.
- The base did the same, so this is not new. But it falls short of the
  ruling "poison is never served as a decision".
- **"Non-Positive" in the loop** includes:
  - Zero: right;
  - Negative: impossible, as `|sine|` is read;
  - an in-band reading: served as a graze, the loop's standing design;
  - any `Err` whose arm is finite, which includes a NaN sine.
- M2m (`(Err, false) → Ok(false)`, a non-finite reach served as a graze)
  **survives every unit row**. Only my G2 probes kill it.

**MINOR-2. X4's change in `rooted` is pinned by no row.** DEMONSTRATED, sure.
- `a_vertex_root_is_levered_on_the_carrier_its_sine_is_read_on` calls
  `root_on` with both regions handed in. It never reaches `rooted`'s choice of
  `span_on` against the printed edge.
- M6 (`rooted` hands `root_along` the printed edge again, the pre-X4 code)
  passes all 13 `build::tests` rows.

**MINOR-3. X2's production consumer is reachable, and has no row.**
DEMONSTRATED, sure.
- The lane says editor-core's trace marks "reach it in no ci test". That is
  true, but such a test is easy to build.
- `review_probe_g4_trace_marks_tilted_plane`: a plane face tilted `s` about
  the sketch's `y`, read across `[−1, 1]²` by 8 rays each way, under
  `(10⁻⁹, 10⁻⁸)`.

  | `s` | 2.0e-9 | 2.4e-9 | 2.7e-9 | 3.0e-9 | 3.5e-9 |
  |---|---|---|---|---|---|
  | marks, base | 0 | 0 | 4 | 6 | 8 |
  | marks, head | 0 | 0 | 0 | 0 | 2 |

- The base draws marks from passages decided at the scene's reach, on rays
  whose run lies within the band of the face. The head refuses them, which is
  right.
- My instrument logged 16 `ray_crossings` reads moving Negative → escalation,
  all in this probe.

**MINOR-4. The trace arc's too-long direction is unpinned.** DEMONSTRATED, sure.
- The arc row (radius 10, tilted `1.2·10⁻⁹`) asserts a definite passage, so it
  is red only on a *shorter* arm: M4c, the old ball radius.
- These survive every row:
  - M4f: the arc at `2r`, a bound from above, which claims a passage sooner;
  - M4i: the arc's reach from its start.
- The ray sites are pinned in both directions at both doors: M4a, M4b, M4e,
  and my M4h (`ray_crossings` from the start) are each red on the ray row.

## NOTE

- **G3.** `circle_crossings` had no production caller at the base. I grepped
  `crates` (`*.rs`) and the `.py` files in the worktree: its only readers were
  the trace test file, which now calls `circle_crossings_to` with `|_| None`.
  M4d has no site. sure.
- **G5.** The shorter span bounds from above the region the Zero is used
  over. For the definite sign, the argument holds for "do the whole spans
  cross". What the definite sign excludes, though, is the overlap reader,
  whose region is the overlap; the screen answers two questions with one
  lever. The lane's row builds the case: a 0.05 tail overlap within the band
  reads definite and goes to the crossing reading, which returns a point.
  - The pair then gets an `EdgeEdgeCross` finding instead of an
    `EdgeEdgeOverlap`. Both are unrecorded contacts, and both are backed only
    by a declared pair, through different rungs.
  - So it is a wrong class of finding, not a silent admission: a census
    record naming the wrong kind. I read it as a defect of class owed a
    row-level decision, not taste.
  - It is recorded on the class row as a design item. likely.
- **G6, the merge.**
  - `trace.rs`: main's `circle_frame` is kept in `circle_crossings_to`, with
    the lane's arc reach.
  - `replace_face.rs`: `corner_of_root` takes `corner_arm(inc.span)`.
  - The repaired arc row is whole and red on M4c.
  - The conic-centre pin falls 1 → 0, consistent with the expect being gone.
  - By value, main's side of the two files brings no new read of the class.
  - Elsewhere, main's merged-in commits bring two:
    - `boolean/zip.rs:1158` (commit `1ae0c82ff8`, after the old base): the
      one-vertex seam's tangent cosine at the vertex, levered by the span's
      cover ball radius, which is pivot-free. Its own comment argues the
      direction for full periods only.
    - `boolean/node.rs:320/339/404`: a second reader of the stored
      `PairSection.lever`, at a node.

    Neither is on the class row. unsure as to class; likely as a sweep gap.
- **G8, the iso row's doc.** "pins the arm, not the lean" is true. My
  instrument saw no lean read; I did not re-take the slow set.
- **G8, `cover-kind-match`.** `span_reach_bounds` is now a gate-derived door,
  and its readers are registered by the gate, which closes my finding. The
  door itself enters through a hand-written `EXTRA_DOORS` dict, though, so the
  next geom-brep reach door is not seen until someone adds it: a one-entry
  instance of the hand-written list it replaces. likely.
- **G8, `arc_cover`'s "one place" sentence.** It is still false. The lane says
  "true again", but topo production reads `cover_over` directly at
  `rim_wedge.rs:85` and `boolean/zip.rs:1158`. The sentence was false before
  this unit; the claim that it is now true is the error. sure.
- **G8, a duplicated doc.** `battery.rs` `junction_arm_rows` carries two doc
  paragraphs on one test. The first describes a different net,
  `(0,0),(1,2),(2,0)`, from the one the test builds, `(0,0),(4,4),(0.3,1)`: a
  stale paragraph left by an edit. sure.
- **G8, the `Reach::lever_from` row** (P2) matches what I found. BAND's row
  now gives `cap_transverse` its bounds. sure.
- **X6.** The loop's one helper reads the bound from below and serves
  non-Positive as a graze. That is behaviourally what the reviewed head's
  "both bounds" loop did. M2c (the bound from above) is red on the renamed
  ellipse row. M2g and M2k are red on the new rows. M2a is red on three rows.
  sure.

## G7: my differential

The instrument is off the branch, in `delta/differential_probe.py`. At each
site it decides the old and the new lever detached, per call.

- **`corner_graze`** (`analytic_root`'s read): the old lever is
  `edge_extent_inf` of the region handed in.
- **`import_root`** (`rooted`, per `root_on`): `root_on` levered on the
  printed edge against the chosen span.
- **`ray_crossings`**: the caller's scene reach against the reach from the
  crossing.

`ci` profile, default ε, geom-brep, topo, step-import, sweep, editor-core:

| site | lane | calls | tests | moves (judged against the old lever's verdict at the same call) |
|---|---|---|---|---|
| corner graze | f64 | 143 606* | 205 | 5, all rows or probes: 3 unit rows, `review_probe_g1`, and the unit's circle row |
| corner graze | Interval | 35 | 1 | 0 |
| import root | f64 | 22 766 | 167 | 0 (span 22 766, fallback 0) |
| ray_crossings | f64 | 23 | 3 | 17: 1 the unit's ray row, 16 my G4 probe |

\* Inflated: the `import_root` probe calls `root_on` twice more, detached,
per call.

**Unreached:**
- `ray_crossings` on Interval and Dual;
- `import_root` on every lane but f64 (it is f64-only);
- the fallback arm of `span_on` on every lane.

I did not re-take 1e-12 or the slow set.

## G9: the lane's reds

- **topo `recourse_roster`** (`edge_join_far_a_turn_on`) and **test-utils
  `predicate_name_coverage`** (`shell_witness.rs:572 test_tally`): both red on
  the base, so main's.
- **sweep `a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta`**
  at `CAD_TOLERANCE_EPS=1e-12`: red on the base, so main's.
- **mesh's stopped row:** on the base, in release with `budget`, the row was
  still running at 900 s and I stopped it there. It is main's slow row, not
  the unit's. Whether it passes is unknown on both trees.
- **What the change filter selects for this diff:** `TIER=closure`,
  `PKGS=editor-core, geom-brep, mesh, pncad, pncad-py, step-export,
  step-import, stl, sweep, topo, verbs, viewer`, with `RUN_PNCAD_PY`,
  `RUN_K_LINT` and `RUN_TOPO_RELEASE` true. The lane ran five of those crates. I ran mesh, pncad, step-export, stl and
  verbs (`ci` profile, 670 tests, all pass). Not run by the lane or by me:
  pncad-py with the python suite, viewer, k-lint, and topo in release.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q6.

- **Q3:** M6, M2m, M4f and M4i survive their rows (MINOR-2 and MINOR-4).
- **Q4:** `arc_cover`'s sentence is still false, and the claim that it is
  true again is false.
- **Q1:** `EXTRA_DOORS` is a hand-written list in a gate that derives the rest.
- **Q2:** `battery.rs` carries a stale doc paragraph.

Ratings, 1 to 5, for the unit as it now stands:

- **Idiom and structure: 4.** One reach door per crate, used consistently.
  The Newton reads every point it stands at once, through one helper.
- **Test quality: 3.** Rows now exist at every converted site, and the
  read-point mutants are red. X4's `rooted` change, the poison rule and the
  arc's unsound direction are unpinned, and X2's consumer has no row although
  one is easy to build.
- **Doc and comment honesty: 3.** The site docs are accurate.
  - "`arc_cover`'s one place is true again" is false.
  - "The trace marks reach it in no ci test" is true, but is offered where a
    row was buildable.
  - A stale doc paragraph sits in `battery.rs`.
