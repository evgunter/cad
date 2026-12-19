# PR 9597, delta read of fix pass 1

Head read: `2d4681764aa6d15523aca64b8174081b8554a66f` (diff from
`c09532049ebe1bce0290902dbc3e879a1d3b424f`). Brief:
`boolean-cones-delta-1.md` at `oneround/briefs` @ `3924bddd4f`.

## VERDICT: APPROVE-WITH-FIXES

No MAJOR. Both of my first report's MAJORs are fixed: the core is now
pinned at every site against the base's lever, and all seventeen of my
mutants go red on this head. Three MINORs remain, each demonstrated:

1. Least-of-the-whole-cone still passes the whole topo suite at the
   edge-edge site (the line cones).
2. The moved class is wider than the body says. A circular arc past half
   a turn has `reach > extent`, so there the head decides `Out` where the
   base refused and refuses where the base read `On`. The body says a
   circle moves nothing and that the only new verdict is `On`. No row has
   `reach > extent`, and "a curved bound at the lesser of its extent and
   its reach" passes the whole suite.
3. The "decided" leg of the two new curved recl rows is a refusal on
   another predicate.

Isolation: I read the fix list `briefs/boolean-cones-fix-1.md`, as the
brief allows. It summarises both reviews' findings and names the other
review's branch; I did not fetch or open that branch, any other report,
or the PR's comments. The PR body calls the octant fixture "the
reviewers'" and cites a PR comment naming main's red; I read neither
beyond the body's own words.

## 1. My findings, one by one

Numbered as in my first report.

| finding | state | how checked |
|---|---|---|
| MAJOR 1, a class of verdicts moves outside the suites | fixed as ruled (accepted and pinned), **in part**: see MINOR 2 | `vtxfac` rows `a_curved_partner_bound…` and `a_vertexs_curved_edge…` go red under the base's lever (F2); probe below |
| MAJOR 2, eleven of sixteen mutants survive | **fixed** | all seventeen re-planted, all red (table below) |
| MINOR 1, hosted gate red | **not fixed, and not this PR's**: the same one row, main's | run 50463632075 read (below) |
| MINOR 2, apex refusal unpinned, two `None`s | **fixed** | `DividerReach`/`Unreached` read; N killed; two by-name rows read |
| MINOR 3, straight corner under half a turn | **fixed** (docs and the open point now name the walk's dividers) | diff read |
| MINOR 4, `line_fans`' Across line at the line's own reach | **fixed** as a stated deviation with a row | I2 killed by `a_line_across_a_sector_is_read_at_its_own_extent` |
| NOTE 1, given sides at the extent | filed, `work/oneround/a-curved-query-edges-given-sides-are-read-at-its-extent.md` | file read |
| NOTE 2, the two-cubes fixture arm | **fixed** | the row is red under M6, F2 and J separately |
| NOTE 3, the tie untested | **fixed** | new row is red under a once-the-tie mutant (below) |

### My mutants on this head

One scratch build of this head with every mutant behind an environment
switch; each run is topo's whole gate suite at ε 1e-9
(`cargo nextest run -p topo --profile ci`, 5369 rows). With no switch set
the suite is 5369/5369.

| mutant | what it does | red rows | suite red |
|---|---|---|---|
| A | corner's divider at `own`'s reach | `walk::a_reflex_corners_bisector_reads_its_shorter_edges_reach` | 1 |
| B | corner's divider at `next`'s reach | the same | 1 |
| C | corner's divider at `Exact(lesser.below())` | `walk::a_curved_corners_divider_and_cuts_read_both_bounds_of_its_reach` | 1 |
| C2 | corner's divider at `Exact(lesser.above())` | the same | 1 |
| N | apex divider given the corner's lesser | `walk::a_whole_turn_apex_corner_reads_four_pieces` | 1 |
| D | the cut's weights swapped | `walk::a_refine_cut_reaches_the_chord_between_its_bounds_far_points` | 1 |
| E | the cut at the greater of its bounds | that row and `walk::a_curved_corners_divider…` | 2 |
| F | `of_bound`: `Conic` from above alone | `recl::a_curved_flanker…`, `recl::a_curved_line_across…`, `vtxfac::a_curved_partner_bound…`, `vtxfac::a_vertexs_curved_edge…`, `dir_rows::a_curved_bound_and_a_divider…`, `walk::a_curved_corners_divider…` | 6 |
| F2 | `of_bound`: `Conic` at `Exact(extent)`, the base's lever | those six and `vtxfac::two_cubes…` | 7 |
| G | `opposite` from above alone | `dir_rows::a_rays_opposite_runs_as_far_as_it_does_at_both_bounds`, `recl::a_curved_line_across…` | 2 |
| H | `fans`: a corner's start ray off its end's support | 48 rows (7 `vtxfac`, 36 integration, 5 other) | 48 |
| I | `line_fans` Start: opposite at the far bound's extent | `recl::a_sectors_line_opposite_is_read_at_the_lines_bound` | 1 |
| I2 | `line_fans` Across: opposite at the start bound's extent | `recl::a_line_across_a_sector_is_read_at_its_own_extent`, `recl::a_curved_line_across…` | 2 |
| J | `cone_classes`' query at the base's lever | `vtxfac::a_vertexs_curved_edge…`, `vtxfac::two_cubes…` | 2 |
| K | `resolve_edge_edge`'s flanker at the base's lever | `recl::a_curved_flanker_is_read_over_its_reach_at_both_bounds` | 1 |
| L | `resolve_edge_edge`'s line from above alone | `recl::a_curved_line_across_a_sector_is_read_over_its_reach` | 1 |
| M6 | `cone_classes`: every ray and the query at the cone's least extent | `vtxfac::two_cubes_an_edge_off_a_long_edge_is_read_beside_a_short_one` | 1 |

These agree with the body's table row for row. The kill rows, run alone
at `CAD_TOLERANCE_EPS=1e-12` and `1e-6` under each mutant but B and H, are red
in the same numbers (the rows build their own band at 1e-9, so the
environment's ε does not reach them).

Three mutants I added for this read:

| mutant | what it does | result |
|---|---|---|
| **M7** | `resolve_edge_edge`: each line cone's rays, its line and the flanker at that cone's least extent | **survives, 5369/5369** |
| **F3** | `of_bound`: a `Conic` at the lesser of its extent and its reach | **survives, 5371/5371** (the suite plus my two probe rows) |
| T1 | `Reading::tied` charges the tie once | killed by `vtxfac::twice_the_tie_over_charges_a_gathered_cones_reading_never_under` (`In at s = 2.85e-8, depth 1.015e-8`) |

## 2. Is the core pinned at each of the four sites?

Against the base's lever, yes, at all four:

- `sectors::fans`: `vtxfac::a_curved_partner_bound…` (F2).
- `sectors::line_fans`: `recl::a_curved_line_across…` (F2, L), and the
  Start and Across opposites by I and I2.
- `vtxfac::cone_classes`' query: `vtxfac::a_vertexs_curved_edge…` (J).
- `recl::resolve_edge_edge`'s flanker: `recl::a_curved_flanker…` (K).

Against least-of-cone, **only `cone_classes` is pinned** (M6, by the
two-cubes row). The edge-edge site passes under it: MINOR 1.

## Findings

### MINOR

**1. The edge-edge site passes under the least extent of the whole
cone.** DEMONSTRATED, `sure`. Mutant M7 carries every ray of each line
cone, its line and the flanker's representative to the least extent in
that cone, and topo's gate suite is 5369/5369. The mutant is live: on a
probe (B's wedge about a line 1 long with bounds of 40, A's flanker of 40
leaving `t = 3e-9` rad past B's bound on its face's plane) the site
refuses on `bool_chord_side` on the head and on `link_wedge` under M7.
The recl rows miss it because in each of them the short thing is one of
the two things compared: `a_sectors_line_opposite…` and
`a_line_across…` compare against the line of 1, and the curved rows
compare against the curved bound. A row needs a short ray that is not in
the comparison, as the two-cubes row has for `cone_classes`. My probe
fixture refuses either way, so it shows a changed predicate and is not
itself that row.

**2. The moved class is wider than the body states, and its other half
is pinned by nothing.** DEMONSTRATED, `sure`.

- The body's "A public body" says a circle's reach from a vertex equals
  its extent, so nothing moves. That holds only up to half a turn.
  `geom_brep::edge_extent_inf` on a unit circle against
  `span_reach_bounds` from the arc's start:

  | span (rad) | extent from below | reach |
  |---|---|---|
  | 1.5 | 1.3633 | 1.3633 exact |
  | 3.0 | 1.9950 | 1.9950 exact |
  | 3.6 | 1.9477 | 2 exact |
  | 4.4286 | 1.6000 | 2 exact |
  | 5.0 | 1.8011 | 2 exact |
  | 6.28 | 2.0000 | 2 exact |

  Past half a turn the extent from below is `max(chord, r(1 − cos(Δt/2)))`
  and falls to 1.6 r while the reach is the diameter. So an arc between
  half a turn and a whole one has `reach > extent`, by up to a quarter.
- At the door, the body's octant fixture with the curved edge at extent
  1.6 and reach `Exact(2)`, head against the base's lever (F2), the same
  for arrangement O (the vertex's own edge curved) and P (the partner's):

  | t | base's lever | head |
  |---|---|---|
  | 4e-10 | `On` | `On` |
  | 5.5e-10 | `On` | refuses |
  | 7e-10, 4e-9 | refuses | refuses |
  | 5.5e-9 | refuses | **`Out`** |
  | 7e-9 | `Out` | `Out` |

  So the body's "the only new verdict is `On`", "every other move is a
  verdict withdrawn" and "the reverse direction for P cannot occur" hold
  for its fixture (reach under extent) and not for the class. Here the
  head newly decides `Out`, and P moves both ways.
- I take the new `Out` as right by the same rule that makes the new `On`
  right: the reach is exact and the arc does run 2 from the vertex, where
  1.6 was a bound from below that the edge exceeds. No decided verdict
  changes to another in either half of the class (the band's gap is a
  factor of ten, the levers differ by at most 1.25).
- Every curved fixture in the suite has extent 20 over a reach of at
  most 11 (or known to 30). Mutant F3, a curved bound at the lesser of
  its extent and its reach, therefore passes everything. One row with
  `reach > extent` (the numbers above) at `fans` or the query closes it.
- "No public body found reaches it" still stands on the body's second
  argument, which I accept `likely`: any body with such an arc (a
  cylinder cut by a plane off its axis leaves one) also needs the other
  solid's edge within about 0.03 to 1 ε rad of the arc's tangent at the
  vertex, and an exactly tangent or a generic edge reads the same under
  both levers. I did not build such a body through the public API; the
  numbers above are geom-brep's own for the arc and the door's for the
  reading.

**3. The curved recl rows' "decided" leg is a refusal.** DEMONSTRATED,
`sure`. `recl::a_curved_flanker_is_read_over_its_reach_at_both_bounds`
ends `assert_ne!(refused_on(&read(1.2e-9, 11.0)), Some("link_wedge"),
"1.2e-8 from below: decided")`. On the head that call returns
`Escalated { Coincidence(CornerBound, Moot) }` on predicate
`enters_material`, at `1.2e-9` and at `3e-9`: the site does not decide,
it refuses on the next predicate. Under F2 the `6e-10` case refuses on
`enters_material` too, so what the row tells apart is which predicate
refuses. That is enough to kill F, F2 and K, but the row's doc and
message promise a decision the fixture never reaches.
`a_curved_line_across_a_sector_is_read_over_its_reach` has the same
third assertion; I did not print what it returns.

### NOTE

**4. The hosted gate is still red on main's row alone.** Run 50463632075
on this head: `test (kernel)` success (8222/8222 at the default ε,
8102/8102 at each of the other two, and a 3-row step 3/3), `lint` success,
`corrupt input (release profile)` success, `mesh budget meter` success,
`slow set` failure at 18/19 on
`boolean::refusal_routes::offer_rows::every_withdrawn_tolerance_stays_withdrawn`,
so `gate ok` fails. Closure run 50463632073: success. The geom-core
standing red did not show in these jobs.

**5. `cut_reach` renames a neighbour's reason.** BY-INSPECTION,
`likely`. `end.reach().over().ok()?` turns a bound that is itself
`Unreached(ApexRuling)` into `CutWithoutFarSide`, and a weight of no one
sign and a spread with no far side share that name too. No tangent-plane
sector has an apex ruling for a bound today, so nothing is misreported;
the name states one of three causes.

## 3. The class

- The 183 moves to a refusal are sound: each is a reading the reach does
  not decide at both its bounds, and a refusal claims nothing.
- The 35 moves to `On` are right for the reason the body gives: no point
  of the edge stands farther than 11 from the vertex.
- The count is for one fixture family. MINOR 2 is the other family.
- No decided verdict flips to another in anything I ran: the first
  report's 14,752 logged cone verdicts were identical base to head, and
  the two probes here move only between a verdict and a refusal.

## 4. `DividerReach` and the `Result` returns

- Production callers of `Dir::of_bound`, `fans` and `line_fans`:
  `cone_classes` (corners and query) and `resolve_edge_edge` (line, fans,
  flanker). Each maps the `Err` to
  `BooleanError::ClassificationInvariant` and returns. None reads on.
  `BoundSupport::Bisector.reach` has no other reader.
- `cone_classes`' query maps its `Err` with `|_|` to a third string, "a
  vertex's edge reads as a divider", dropping `why`. It still refuses.
- In release the `debug_assert_ne!` and `debug_assert!` compile out and
  the same paths return the typed invariant with `why.what()`. In a
  debug build an apex ruling reaching either site panics before the
  typed error. Both are loud; neither yields a reading. The hosted
  release-profile job is green.
- The two "cannot reach" arguments hold as I read them in the first
  pass: apex partners go to `nappe_classes` before `fans`,
  `BoolSector::plane` refuses an apex sector before `line_fans`, and
  `bounds` holds end edges.

## 5. Defects the pass introduced

- No production line added by the pass holds a rounding bound at `f64`:
  outside the tests the diff adds no numeric literal.
- Test tolerances: the walk row holds the walk's cut to `Dir::drawn`
  within relative 1e-12 and to the chord crossing within relative 1e-9.
  These compare two spellings of one quantity in a fixture and passed
  under no mutant and failed under C, C2, E, F and F2, so they bind.
- `departure::a_curved_bound_is_levered_at_its_reach_from_the_vertex`
  now checks the bound from below as `|below − √101| < 1e-9`. That is
  two-sided: a bound from below that came out over √101 by 5e-10 would
  pass. `unsure` that it matters, since the sample lands on the major
  axis's end.
- The restated two-cubes row is stronger than before (red under M6, F2
  and J, where the old fixture's arm was always 1e-6). The reflex row
  now walks both orbit orders (A and B both red).
- The tie row's thresholds spell the band's zero by hand as `1e-9`; it
  binds (T1).

## 6. Style lane, on what the pass added

Questions exercised: Q1 (near-parallel roles), Q2 (comment doing the
code's work), Q3 (can this test fail), Q4 (premises cited elsewhere), Q5
(promises not kept), Q6 (each disclosed deviation), Q7, Q8 (whole file
for `bound_side.rs`, `dir.rs`, `dir_rows.rs`; the diff hunks with their
functions elsewhere).

1. **Q1, `likely`.** `bound_side::Unreached` is the crate's second type
   of that name: `geom_core::solved::Unreached` is already imported bare
   in `region.rs` and matched in `ray_walk.rs`, with an unrelated
   meaning (a solve that did not reach).
2. **Q1, `sure`.** Three spellings of "a divider had no extent" at the
   sites: `why.what()` twice and the query's own literal string.
3. **Q5, `sure`.** MINOR 3: a row whose message says "decided" on a
   refusal.
4. **Q5, `sure`.** The PR body's circle claim (MINOR 2). The body is
   where this change's record lives, so it should not state it.
5. **Q5, `likely`.** NOTE 5: `CutWithoutFarSide` names one of three
   causes, and can stand for a neighbour's `ApexRuling`.
6. **Q3, `sure`.** No fixture has `reach > extent` (F3), and no recl
   fixture has a short ray outside the comparison (M7).
7. **Q3, `unsure`.** The tie row's `over > 0` is satisfied by any one
   refusal past the offset; the per-verdict assertions are what bind,
   and they do (T1). At a band whose zero is far above 1e-8 the row
   would decide nothing and still pass, but its band is fixed.
8. **Q2, `unsure`.** "`bounds` holds end edges alone" is a comment and a
   `debug_assert!` over a `BoundSupport` that admits a `Bisector`; the
   type could say it. Part B deletes the seam, so this may not be worth
   doing now.
9. **Q6, `likely` fine.** The declined items read as improvements or as
   part B's, except "the fuzzers draw `reach = extent`": declining it is
   reasonable, but it is why the site rows have to carry both orders of
   reach and extent, and they carry one.
10. **Q4, `sure` fine.** The `picture.rs` "the base" prose, the
    `outside_the_arm` census and the `Cone::gathered` doc now match the
    code; I found no remaining citation of the point picture as built.
11. **Q7, `unsure`.** `Dir::of_bound(..).map(|_| ())` in the dir row to
    compare an `Err` reads oddly beside `matches!`; taste only.

Rubric for the pass: idiom 3, tests 3, docs 3 (the tests would be 4 with
the two rows MINOR 1 and 2 ask for).

## What I ran and what I only read

Ran, all on `2d4681764`, own target directory outside the worktree,
`RUST_MIN_STACK=8388608`, one build at a time:

- topo's gate suite at ε 1e-9: no mutant 5369/5369; seventeen mutants
  plus M7 and F3, one whole-suite run each (table above).
- The kill rows under fifteen mutants at ε 1e-12 and 1e-6.
- T1 against the two tie rows.
- Three probe rows of mine (geom-brep arc numbers; the octant with a
  major arc; the edge-edge site with a short line and the curved
  flanker), under no mutant, F2 and M7.
- Hosted: read runs 50463632075 and 50463632073 and the logs of the
  slow-set and kernel-test jobs.

Not run: sweep, verbs, pncad and the other crates locally; topo's slow
rows locally (the hosted slow-set job ran the 19 the diff touches); the
interval backend; a public-API body with an arc past half a turn.

Read only: `DividerReach` and its callers, the release behaviour of the
debug asserts, the docs and tracker files, the body's counts of 183 and
35 (I did not re-run its 1600-reading sweep).

My instrument (the switches, the probes) was never committed to the PR's
branch; the worktree is restored to the head.
