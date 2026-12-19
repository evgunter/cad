# Delta read 1 of PR 9597, after fix pass 1

Frozen head `2d4681764aa6d15523aca64b8174081b8554a66f`, fetched by sha and
read detached; my first read was on `c09532049e`. No other review was
fetched or read. I did see the first 300 characters of one PR comment by
`evgunter` while listing comments: it names the red `gate ok` as main's
`offer_rows` row, and is no review.

## VERDICT: APPROVE-WITH-FIXES

No MAJOR. Both MAJORs of the two reports that were mine are fixed in the
code, checked by re-planting my mutants and by a sweep of my own. What is
left is small (two MINORs, notes and style) plus one thing that is not the
lane's to fix: `gate ok` is still `failure` on this head, on main's
standing red alone.

## My findings, one by one

| first report | now | how I checked |
|---|---|---|
| MAJOR 1, `Dir::of_bound`'s curved and divider arms pinned by nothing | **fixed** | all 13 of my mutants red, table below |
| MAJOR 2, gate red and the body silent | **fixed in part** | the body and a PR comment now name it and the slow-set regex matches the row; `gate ok` is still `failure` on run 50463632075, the slow set's one red being main's `every_withdrawn_tolerance_stays_withdrawn` (18 of 19 passed) |
| MAJOR 3, the differential blind, a moving class unreported | **fixed** | the class is stated, counted and pinned both ways; my sweep agrees (below) |
| MINOR 4, two sources of `None`, no rows | **fixed** | `DividerReach` / `Unreached`; a row per site for the cut; the apex's `Unreached` rowed in the walk and at the door |
| MINOR 5, the two-cubes fixture's arm | **fixed** | the fixture is `octant_reads`, each face's arm the lesser of its own two bounds; red under b0 |
| MINOR 6, the M2/M3 rows hold exact reaches only | **fixed** | `a_curved_corners_divider_and_cuts_read_both_bounds_of_its_reach` kills a8 and a12 |
| NOTE 7, "past half a turn from each edge" | **fixed** | the row's doc and `Orbit::corner`'s comment read right |
| NOTE 8, a curved query edge's given sides | filed, not fixed (out of scope, as ruled) | `work/oneround/a-curved-query-edges-given-sides-are-read-at-its-extent.md` |
| NOTE 9, the tie untested | **fixed** | `twice_the_tie_over_charges_a_gathered_cones_reading_never_under` (read; green in the suite) |

## 1. My mutants, re-planted on this head

One instrumented build, each mutant behind an environment switch, the
whole of topo's fast set at the default ε:
`RV_MUT=<m> cargo nextest run -p topo --profile ci`. With no mutant:
`5369 tests run: 5369 passed, 565 skipped`.

| mutant | red rows |
|---|---|
| a1 `of_bound` `Conic` at `Exact(extent)` | 7: `recl::a_curved_flanker…`, `recl::a_curved_line_across…`, `vtxfac::a_curved_partner_bound…`, `vtxfac::a_vertexs_curved_edge…`, `vtxfac::two_cubes…`, `dir_rows::a_curved_bound_and_a_divider…`, `walk::a_curved_corners_divider_and_cuts…` |
| a2 `of_bound` `Conic` from above alone | 6: the same but the two-cubes row |
| a3 `of_bound` `Bisector` at `Exact(arm)` | 2: `dir_rows::a_curved_bound_and_a_divider…`, `walk::a_curved_corners_divider_and_cuts…` |
| a4 `of_bound` `Bisector` from above alone | 2: the same |
| a5 `opposite` not reversed | 92 |
| a6 a corner divider at its own edge's reach | 1: `walk::a_reflex_corners_bisector…` |
| a7 the cut's weights swapped | 1: `walk::a_refine_cut_reaches…` |
| a8 the cut from below alone | 1: `walk::a_curved_corners_divider_and_cuts…` |
| a9 `vtxfac`'s query edge from above alone | 1: `vtxfac::a_vertexs_curved_edge…` |
| a10 `recl`'s flanker from above alone | 1: `recl::a_curved_flanker…` |
| a12 an edge's reach into the cut from below alone | 1: `walk::a_curved_corners_divider_and_cuts…` |
| a14 `recl`'s line from above alone | 1: `recl::a_curved_line_across…` |
| b0 least extent of the whole cone | 1: `vtxfac::two_cubes…` |

Thirteen of thirteen red; nine survived on the first head. The counts match
the body's table for the mutants we share. I ran the default ε only, not
1e-12 and 1e-6, and did not plant the other sixteen of the lane's.

## 2. Do the rows pin a reach apart from its extent at each site?

- `vtxfac::cone_classes`: yes, for a partner's curved bound and for the
  vertex's own curved edge, under the base's lever (a1), from above alone
  (a2, a9) and under least-of-cone (b0).
- `recl::resolve_edge_edge`: yes, through the function itself
  (`edge_edge_on_a_prism`), for the flanker (a10) and the line (a14), and
  under the base's lever (a1).
- `sectors::fans`, `sectors::line_fans`: through the two sites above and
  the two `line_fans` rows. I did not plant a mutant inside `line_fans`.
- One gap, MINOR 1 below: a divider whose reach differs from its arm is
  read at the door and in the walk only. No row at a site holds one in a
  fan.

## 3. The class

My own sweep, on the lane's octant fixture with my placements: the
partner's edge along `−y` curved (P) or the vertex's own edge curved (O),
reach from below √101 and from above 11 or 30, the other edge leaving `t`
off it in eight directions round it, 101 tilts from 1e-12 to 1e-7 on a log
grid, 3232 readings, under the head and under the base's lever (a1).

| arrangement, reach above | base's lever → head | readings | `t` |
|---|---|---|---|
| P, 11 | `Out` → refuses | 18 | 5.0e-10 to 1.3e-9 |
| P, 11 | `On` → refuses | 12 | 5.0e-10 to 8.9e-10 |
| P, 30 | `Out` → refuses | 18 | 5.0e-10 to 1.3e-9 |
| P, 30 | `On` → refuses | 12 | 5.0e-10 to 8.9e-10 |
| O, 11 | `Out` → refuses | 18 | 5.0e-10 to 1.3e-9 |
| O, 11 | `On` → refuses | 12 | 5.0e-10 to 8.9e-10 |
| O, 11 | refuses → `On` | 48 | 5.0e-11 to 1.3e-10 |
| O, 30 | `Out` → refuses | 18 | 5.0e-10 to 1.3e-9 |
| O, 30 | `On` → refuses | 36 | 3.5e-11 to 8.9e-10 |

144 to a refusal, 48 to `On`, 3040 unchanged. **No decided verdict changes
to another decided verdict**, in any placement, inside or outside the
octant. The shape is the body's; the counts differ because the grid and
the placements do (the wider `t` ranges are the diagonal placements, whose
offset from a face is `t/√2`).

- **The refusals are sound.** Each is a reading in band at the reach from
  below (10.05·t under the escalation) that the base decided at 20, a
  length the edge does not reach from the vertex, or one decided from
  above and in band from below.
- **The new `On` answers are right under the rule.** They occur only for
  the vertex's own curved edge with its reach known to 11, where 11·t (or
  11·t/√2) is under the zero: the tangent is within the zero of the
  partner's edge or face over every length up to the reach's bound from
  above, so the reading is a definite Zero at both bounds. The base read
  it at 20 and found it in band. This is a first-order statement about the
  departure's tangent, as the base's was; the edge's bend is not the
  cone's to read.
- **"No public body reaches it".** The argument holds as far as I can
  read it: a circular arc's far distance from an endpoint is its set's
  diameter, so circles (cylinder and cone rims, fillet edges) carry
  `reach = extent`; an ellipse off its major axis's ends does not, and
  there the class needs another body's edge within about 0.03 to 1 ε rad
  of the rim's tangent without being on it. **I did not build a body
  through the public Boolean** (the one ellipse fixture I know,
  `oblique_rim_wall_from`, is not a closed solid), so this stands read
  only. An oblique cut of a cylinder is geometry people write; a second
  body's edge 1e-10 rad off its tangent at the seam vertex is not.

## 4. `DividerReach`, the `Result` returns, the debug asserts

- No caller drops an `Unreached` into a decided reading. `of_bound`
  propagates it; `fans` and `line_fans` propagate it; `cone_classes` and
  `resolve_edge_edge` turn it into `ClassificationInvariant` with
  `why.what()`; `cut_reach` turns a neighbour with no extent into
  `CutWithoutFarSide`; the only `unwrap`/`expect` are in tests. Read
  against every use of `.over()`, `DividerReach::` and `of_bound(` on the
  head.
- The asserts in release: `debug_assert_ne!` and `debug_assert!` compile
  out, and the same line returns the typed `ClassificationInvariant`, so
  release stays loud. In a debug build the same event is a panic. See
  MINOR 2.

## 5. What the pass introduced

- Nothing at `f64` holds a rounding bound in production lines of the
  delta: the production changes are the enum, three signatures, two error
  mappings and docs. The rows' tolerances (`1e-9`, `1e-12` relative) are
  test assertions.
- Restated rows. The departure row now holds `support()`'s reach to the
  rim's own numbers (√101, under 11.5), stronger than before. The reflex
  row walks both orbit orders, stronger. The two-cubes row moved onto
  `octant_reads` with honest arms and still dies under b0, and gained a
  curved case. None is weaker than the contract.
- No new defect found.

## Findings

### MINOR 1. `boolean::vtxfac`, `boolean::recl` tests: no site row holds a divider whose reach differs from its arm. Confidence: sure.

a3 and a4 (a `Bisector` at its arm, or from above alone, in `of_bound`)
are killed by `dir_rows::a_curved_bound_and_a_divider…` and the walk's
curved-corner row, never by a row at a site. Since `of_bound` is the one
constructor, a site cannot read a divider otherwise without that door
changing, so this is a thin spot, not a hole: a fan built with a divider
of reach `Between(1, 2.5)` and arm 40 in `octant_reads` would close it.

### MINOR 2. `vtxfac::cone_classes`, `recl::resolve_edge_edge`: a debug build panics where a release build refuses by name. Confidence: likely.

Three `debug_assert`s sit on paths that also return a typed
`ClassificationInvariant`. By my reading none can fire (the first report's
MINOR 4), and no row can reach them, so nothing shows which behaviour a
caller gets. `BoolSector::plane`'s own doc, next to one of them, says the
apex is refused "by name, never a panic". Two answers to one event by
build profile is a choice someone should make on purpose.

### NOTE 3. `gate ok` is `failure` on the frozen head. Confidence: sure.

Run 50463632075: `change filter`, `lint`, `test (kernel)` (default ε, ε
1e-6 and 1e-12, doc-tests), `mesh budget`, `corrupt input` success; `slow
set` failure, 18 of 19, the one red main's
`boolean::refusal_routes::offer_rows::every_withdrawn_tolerance_stays_withdrawn`;
closure 50463632073 success. Not the diff's, disclosed, filed. Whether it
merges over a red gate is the orchestrator's call.

### NOTE 4. The tie row. Confidence: likely.

`twice_the_tie_over_charges…` can fail and asserts more than "never
under": every decided verdict has the far end past the offset by more than
the zero. It holds one offset (1e-8), along one axis, for a unit edge. It
is evidence for the claim on that fixture, not a sweep of ties.

### NOTE 5. The public-body claim is argued, not executed, by the lane and by me. Confidence: sure.

Section 3. If Ev's word on PR 8299 is the test, the argument is the kind
it asks for; I flag only that nobody has run a body.

## Style

Questions exercised on the delta: Q1, Q2, Q3, Q4, Q5, Q7. Not Q8 this
time (no whole file re-read), and Q6 only as far as the declined items.

- **Q1.** `crates/topo/src/bound_side.rs`, `Unreached`. A fourth type of
  that name in the crate's reach: `region::Unreached`,
  `geom_core::solved::Unreached`, `splitting::parallel_face::FaceUnreached`,
  each meaning something else. Confidence: sure.
- **Q7.** `crates/topo/src/star/walk.rs`, `Bound::reach` returns
  `DividerReach` for an edge too (`DividerReach::Over(departure.reach()…)`).
  The type is named for one of the two things it carries. Confidence:
  sure.
- **Q2.** `Star::cut_reach`'s doc says it is "the arithmetic of
  `Dir::drawn`", a second spelling reconciled by a comment. Here the
  comment is backed: the curved-corner row holds the two together to 1e-12
  and a7, a8, a12 die on it. Recorded as the class the brief names, with
  its guard. Confidence: sure.
- **Q2.** `vtxfac.rs` and `recl.rs`, the three comments above the debug
  asserts ("an apex ruling bounds only an apex's sectors, and … was read
  in closed form above"). Each asserts an invariant held by code forty to
  a hundred lines away, enforced in debug builds only. Confidence: sure.
- **Q3.** The new rows can fail; each died under at least one mutant. The
  two `…refuses_by_name` rows build the refused support by hand, so they
  pin the mapping and not that the walk ever produces it. Confidence:
  sure.
- **Q4.** `EdgeReach::outside_the_arm`'s doc is now a rule ("a reader
  that builds a corner's arm here … is a seam, and names itself as one")
  where it was a census. `walk.rs`'s `turned` is the lesser of a corner's
  two reaches taken through it and the doc carves that case out in the
  same sentence. The carve-out reads as written to fit the caller.
  Confidence: likely.
- **Q5.** `Dir::opposite`'s doc now says what it drops (the far vertex,
  a drawn sum). True to the code. Nothing checks that it is only called on
  a ray. Confidence: sure.
- **Q6.** The declined style items each point at part B as the unit that
  removes them (`seam`, `of_bound` beside `of_departure`, two lengths per
  variant). Part B is a named row, so they are scheduled. Confidence: sure.
- **Q7.** `octant_reads` and `octant_reads_at` are a good fold of the
  hand-built fixture; `recl`'s `chord_sector` / `rim_support` and
  `vtxfac`'s `chord_to` / `curved` are the same two helpers written twice,
  in two test modules. Confidence: sure they are two; taste that it
  matters.

## What I executed, and what I only read

Executed: the instrumented build on `2d4681764a`; topo's fast set with no
mutant (5369 green) and under each of 13 mutants; a 3232-reading sweep
under the head and under the base's lever; the CI record of runs
50463632075 and 50463632073 and the slow-set job's log.

Read only: the delta's production lines, every reader of `DividerReach`,
the tie row, the PR body's class section and its public-body argument.

Not done: ε 1e-12 and 1e-6; the slow rows; sweep; the lane's other sixteen
mutants; a body through the public Boolean.
