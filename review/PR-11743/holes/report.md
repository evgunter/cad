# Review of PR 11743: the three later units

Head `7e80650deb`. In scope: an edge between a spline wall and a round surface,
a vertex only a spline wall or a spline edge fixes, a printed section against
the import's own fit, the change to `spline_trim`, and the table moved to
`topo::carrier_crossing`. Left out: PR 11562 and the first unit.

> **Corrected in `report-2.md`:** seed 3 has no whole loop. Its edge #2011 is an open
> arc on a flat spline wall, so M1's "none at an open arc" is not the whole story.

## Verdict: APPROVE-WITH-FIXES

- **No wrong body comes in by this PR**, and nothing that main reads is lost.
- One MAJOR: the third unit does not work where the edge is a whole loop, which
  is what a drill's mouth in one wall is. Sound files of ours refuse there with
  the very message of the row that this PR closes. It should be mended, or the
  row reopened and the PR's text corrected, before the merge.
- One MINOR of weight: the order of a file's entities can still decide whether
  the file imports. Main does the same.

`file:line` is in `crates/step-import/src/build.rs` at the head unless another
file is named.

## MAJOR

### M1. `beside_a_wall` answers nothing for an edge that is a whole loop (sure)

`build.rs:1187`, by `span_on` (2552), after `of_one_turn` (called at 1274 and
1990).

The built carrier of a loop is a clamped spline of one turn, with no period.
Both ends of the edge are one vertex, so both feet are one parameter, and
`span_on` returns a stretch of no length. `runs_beside` answers "the carrier has
no piece over the edge's interval", the `ok()` drops that, and the edge refuses
as before this PR. The printed curve itself had just been certified: with the
reads printed (`RVD=1`), the first of the two says `Ok(true)` and the second is
that error.

**Failing input, an ordinary one.** Seed 1 of my draw (`rv gen 1`: a loft with a
countersunk hole), written with 7 significant digits and an uncertainty of 1e-7,
its last digit, read at ε 1e-9:

> entity #1025: the file's statements miss each other by at least 1.135e-7 m
> (`Reading::EdgeOnDescription`), in the band

Edge #1025 is the mouth. Judged on the file's digits alone, its curve stands
0.675 of the uncertainty off the wall and 0.460 off the cone.

**How often.** I cut the 25 bodies of my draw that have such a loop to 7, 8 and
9 digits (74 files). 42 import and 32 refuse. Eight of the 32 refuse with this
message, on 6 bodies, and **all eight at a whole loop**, none at an open arc. In
six of the eight the printed curve is within the uncertainty of both surfaces.
The other two are 1.11 and 1.22 of it off, so their refusal is right. The list is
`tools/nat-judged.txt`.

The same shows with a bump of half the uncertainty laid on a mouth of the
uncut file (`tools/lies.py`, seeds 1 and 3): it refuses at 1.05e-9 m. On open
arcs the unit does what it says: seeds 8, 18 and 21 take bumps of 0.5 and 0.9.

At full digits no body of my draw meets it, at any of the three ε.

No test has a loop here. The three curves of
`a_curve_near_both_walls_is_their_edge_whatever_the_fit_beside_it` are open.
The row `an-honest-printed-section-refuses-against-the-imports-own-second-fit`
is closed as if every edge at a spline wall were served.

## MINOR

### m1. The order of the file's entities can decide whether it imports (sure; main too)

`rooted` (3987) takes the first definite root in edge and face order.
`crossed` (4106) cannot mend it, since it skips every pair that
`topo::root_along` solves (`solved`, 4145).

**Failing input:** seed 24, a loft with two flat walls 5.04e-4 rad apart, cut by
a torus. The walls are read as planes, so the vertex is where their line meets
the torus, and that is well placed. The fitted section of the torus with one
plane also crosses the other plane there, at almost no angle, and that root is
off by 2.85e-9 m at ε 1e-9 and by 2.6 mm at 1e-6. Which one is taken is the
file's order.

| ε | shuffled copies | import | refuse |
|---|---|---|---|
| 1e-9 | 12 | 6 | 6 |
| 1e-6 | 6 | 4 | 2 |
| 1e-9, uncertainty stated 1e-6 | 8 | 3 | 5 |

Main, 6 copies: 2 import, 4 refuse. So this PR does not cause it, but its
sentence "the carrier is chosen by its kind, never by the file's order" holds of
crossings alone, and not of vertices. In the third line of the table the root
agrees with the file, so `crossed` is never asked, and the edge then fails to
certify: a *rooted* vertex is not proved within ε of every surface around it.
No wrong body came of it. This is the one refusal of my draw, and I found no row
for it.

Ten other bodies, three shuffles each: all import, vertices the same to
1.6e-12 m.

### m2. A search that ran out is passed over in `crossed` (likely)

`build.rs:4136-4141`. `span_on` and `param_at` return an error where their
search reached its cap. `crossed` treats that as "no crossing on this carrier"
and goes on, so the vertex can refuse as not yet supported. `build_vertices`'
own doc promises `BuildSpent` "where a cap is why". By reading; I have no file
that reaches the cap.

In the same lines the span is read at the run's band and the seed at the file's.
An edge printed coarser than the run's ε may have no span, and its crossing is
then passed over in silence. By reading.

### m3. Several of the new checks have no test that goes red (sure)

I broke 24 checks, one at a time, at ε 1e-9. Fifteen were noticed. The other nine
passed all of `build::` and `geometry::` and the `a_drilled`, `a_folded`,
`a_marched`, `a_ringed` and `a_section` files, slow set included:

- the order of the carrier kinds, reversed (7: `CarrierKind::ORDER`, 4073);
- a crossing the file contradicts no longer gives way to one of its kind that
  the file agrees with (8: 4179);
- the section no longer read at the file's band first (11: 1268), and the print
  no longer held to that branch (22: 1275). The tests I ran hold few files whose
  band is not the run's;
- the band of `beside_a_wall` a thousand times too wide at its far end (23:
  1184);
- a crossing's reading in the band dropped, not reported (24: end of `crossed`);
- the span not kept to one turn of a carrier that repeats (19:
  `carrier_crossing.rs:310`);
- a stretch left unread beside a crossing, or inside the span, ignored (16 and
  18: `carrier_crossing.rs:221`, `213`). These two checks are the old table's, and
  topo's unit tests, which I could not build, may hold them. No test of the
  import does.

`CarrierKind::ORDER` and "the file agrees" are the two rules the PR gives for
choosing a crossing, so those two matter most.

## NOTE

- **n1 (sure; main too, not this PR).** A file whose loop is split in two arcs,
  with one of them printed along the *other* arc backwards, states one arc there
  and back, a slit, and imports as the whole round hole. Seed 28, split at 0.04
  or 0.5. On a plain circle, flipping one `same_sense` flag does it on main too.
  It is the one false statement of claim 1's kind that came in. Worth a row.
- **n2 (sure).** Of files stated coarser than ε, the commonest refusal is "a built spline
  carrier whose end does not project onto it" (24 of the 70 refusals of the
  coarser files at ε 1e-9). Mostly at a line or a circle between a cap and a wall. It
  is a `Topology` fault, which blames the file. I did not trace the cause.
- **n3 (unsure).** `crossing_along` looks an eighth of the edge past its ends
  (`carrier_crossing.rs:302`). For an edge shorter than 8 uncertainties, a second
  crossing within the uncertainty of the print can lie outside that. Such an edge
  most likely refuses for its length first.
- **n4 (sure).** The draws differ: I count 25 of 62 read on today's main where the
  body says 5 of 51 (its main is older), and one refusal at 1e-9 where it says
  none (seed 24).

## The claims

**1. No wrong body.** Holds for this PR; see n1 for what main lets in. Judged by
`tools/st.py`, which evaluates the file's own numbers and knows nothing of the
kernel.

- Edges (seeds 1, 3, 8, 18, 21, 28): a bump or a wave of 1.5, 3, 10 or 30
  uncertainties, a step back, a run there, back and there again, and a skipped
  stretch all refuse. Of 0.5 and 0.9, what comes in is the native body (vertices
  within 5e-10 m, edges within 2.4e-11 m of their surfaces).
- Split loops (seed 28, split at 0.04, 0.5, 0.9): honest prints import, the long
  arc and one through the curve's start included. A print of the other arc
  refuses, but for n1. A fold inside a coarse file's band imports as the right
  body.
- Vertices, on caps and where walls join smoothly (seeds 4, 15, 16, 18, 20, 21):
  75 moved by 0.8 of the uncertainty come back at the true point; 375 moved by
  1.5 and up refuse.
- A second crossing nearby (`rv near`: a drill that grazes a loft's corner edge
  and cuts 5 mm or 1.5 mm out of it): one end put on the other, either way, and the
  two exchanged, all refuse at the file's own uncertainty, and at 1e-4, 1e-3 and
  1e-2. The honest files import at their own and refuse at the coarse ones.

**2. One arc.** Holds, by reading and by a probe. Both curves have to be
certified in a tube that holds one arc, each beside the same settled point. My
probe `rv_two_arcs_at_a_neck` puts two arcs of a saddle's section 0.28 down to
8.9e-4 m apart, with the file's band from 1e-9 to 1e-2: the other arc was never
taken. (The probe's last assertion fails, for its own seeds on the cylinder are
rough. That is my probe and not the code.) What does not hold is that the check
answers at every use: M1.

**3. The vertex.** A *crossing* is proved within ε of every surface, or refuses.
A *root* is not, and order can change the answer: m1.

**4. Nothing lost.** Holds.

| ε | exported | main reads | head reads |
|---|---|---|---|
| 1e-9 | 62 | 25 | 61 |
| 1e-6 | 33 | 11 | 32 |
| 1.37e-12 | 12 | 4 | 12 |

Each comes back with the native count of faces, edges and vertices and the
native volume, within the two measurements' bounds. With numbers cut to 7 and 8
digits and the uncertainty stated coarser, 380 readings: main reads 138, head
303. For those I compared the counts and not the volumes. The 74 files of M1:
main 20, head 42, all 42 with the native counts and volume. Nothing that main reads was
refused by the head in any of these.

**5. The table's move.** By reading, the same checks in the same order; only the
words of the refusals changed. topo's 20 offset tests in `tests/all.rs` pass at
1e-9. topo's own unit tests I could not build in the memory here.

**6. Cost.** Close to linear in the holes. One wall, read at ε 1e-9:

| holes | 1 | 2 | 4 | 6 |
|---|---|---|---|---|
| seconds | 2.6 | 3.8 | 7.4 | 10.2 |

Nine and more were not measured: my generator could not measure the volume of
the nine-hole body, and gave no file. Main reads none of these.

**7. Mutants.** See below and m3.

**Main merged in** (`fda858234c`): no conflict. `cargo check -p topo -p
step-import -p pncad --all-targets` passes. On the merged tree,
step-import's `build::` and `geometry::` unit tests (52) and the drilled-wall,
folded, marched, ringed and section files (33) pass at ε 1e-9. Main has gained
`Surface::EllipticCylinder` since the branch point. It falls into the new code's
`_` arms, so an edge of one with a spline wall goes to `round_against_wall`. It
compiles without a word, and I did not probe it.

## Mutants

`probes-and-mutants.patch` applies to the head. `RVM=n` switches one on.

| n | what is broken | noticed by |
|---|---|---|
| 1 | `beside_a_wall` off | `a_curve_near_both_walls_is_their_edge…` |
| 2 | any certified arc taken | `a_curve_beside_a_wall_names_its_own_branch` |
| 3 | the built curve's arc not asked | the same |
| 4 | the printed curve's arc not asked | `a_curve_near_both_walls_is_their_edge…` |
| 5 | a crossing not proved on the surfaces | `a_vertex_on_a_fitted_section_is_proved…` |
| 6 | a second crossing never ambiguous | the same |
| 7 | carrier kinds in the reverse order | **nothing** |
| 8 | "the file agrees" not preferred | **nothing** |
| 9 | a contradicted root taken | `a_root_at_a_graze_gives_way…` |
| 10 | the branch read about the start, not the middle | the two `a_hole_over_a_…_edge` tests |
| 11 | no section read at the file's band | **nothing** |
| 12 | which side the wall's piece is on, for round against wall | `a_loft_with_one_span_a_cone_reads_back` |
| 13 | `spline_trim`: a print that runs twice | `an_arc_printed_as_its_whole_closed_curve…` |
| 14 | `spline_trim`: the whole curve at a closed start | `a_spline_edge_its_vertices_do_not_place…` |
| 15 | no eighth past the span's ends | `a_ball_cut_from_a_wall…`, `a_hole_through_two_walls…` |
| 16 | an unread end beside a crossing ignored | **nothing** |
| 17 | the seed not brought to the span's turn | `a_rounded_mouth_in_a_wall_reads_back` |
| 18 | an unread stretch inside ignored | **nothing** |
| 19 | the span not kept to one turn | **nothing** |
| 20 | an unproved crossing does not refuse | `a_vertex_on_a_fitted_section_is_proved…` |
| 21 | an ambiguous crossing passed over | the same |
| 22 | the print not held to the file band's branch | **nothing** |
| 23 | the far end of `beside_a_wall`'s band × 1000 | **nothing** |
| 24 | a reading in the band dropped | **nothing** |

Of the PR's new unit rows, two were turned red by none of mine: the branch an
edge is on, and the split hole (for which the PR names a mutant of its own). Of the eight round trips, two were never
turned red by a mutant of mine: `a_drilled_wall` and `a_countersunk_wall`.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7, and Q8 for `build.rs`. Q6 only
through the closed row.

**The ones that matter most: S1, S2, S3.**

- **S1. Which pairs `root_along` solves is written in three places** (sure; Q1,
  Q2). `build.rs:4145-4149` (the `solved` match, whose name says the opposite of
  what it holds: it is true where `root_along` does *not* solve), the doc of
  `crossing_along` (`carrier_crossing.rs`, "It is for the pairs…"), and
  `root_along` itself (`offset_derive.rs:1958`). Nothing keeps them in step. A
  pair that `root_along` learns or drops makes `crossed` ask twice or never. m1 is
  what it looks like when a pair is solved, but badly. The class: a caller that
  knows by heart what a callee refuses. I would look at `served_pair` and
  `pair_names` for more.
- **S2. An error is turned into "no" by `ok()?` and `continue`** (sure; Q7).
  `beside_a_wall` has five `ok()?` (1168-1212) and `crossed` a `let … else
  { continue }` over two `Result`s. M1 and m2 are both this: the reason existed,
  in words, and was dropped, so the refusal names the wrong cause. "`None` where
  any of it is not proved" in the doc makes it sound meant.
- **S3. The module's own account of the build does not know of this PR** (sure;
  Q4, Q5). `build.rs:1-48`, steps 2 and 3, and the "Fixed" list of
  `build_vertices` (from 3602) name `own_piece` and `topo::root_along`, and
  neither `beside_a_wall` nor `crossed`. Someone reading the header learns that a
  vertex is a root or an end or a foot, and that no longer covers it.
- **S4. `beside_a_wall` (1168) and `own_piece` (2053) are two answers to one
  question** (sure; Q1): is this print the edge in its own right? They take the
  same evidence and differ in the band they allow, in what they do when the ends
  meet, and in whether they build the carrier again (`running_beside`,
  `of_one_turn`). The row that was filed
  (`a-flat-spline-walls-section-refuses-against-the-closed-form-it-is-read-as`)
  is a third place where the question is not asked at all. The class is every
  caller of `on_description`.
- **S5. "Agrees with the file" is spelled three times** (sure; Q1): the closure
  in `build_vertices` (3677), the closure in `crossed` (4121), and
  `file.agree_at` in `place`. All read `Reading::VertexBuilt` over the same
  distance.
- **S6. `off_surface` (4218) beside `geom_brep::implicit_residual`** (likely;
  Q1). Both say how far a point is off a surface. One is a distance with the
  spline's case, the other a residual without it. A reader has to find out which
  is safe to compare with ε.
- **S7. `crossed` is long and deep** (likely; Q7): over a hundred lines, three
  loops and a match of seven arms, with three separate outcomes held in `Option`s
  and ranked at the end. `astray` is an `Option<Point3>` outside and an `Ordering`
  inside (4179, 4194).
- **S8. `march_refused` is handed an empty text** (sure; Q7), `build.rs:1928`.
  It is right only as long as the arm reached there does not print it. Nothing
  says so but the other function's body.
- **S9. The bulged wall is built three times in the tests** (sure; Q1), about
  5203, 5307 and 5458, with the same net.
- **S10. "The moved surface" now reaches an import's reader** (likely; Q5),
  `carrier_crossing.rs:74` and `108`. These are the offset's words. An import
  moves nothing, so the refusal reads oddly there.
- **S11. The closed row and the PR body say more than is so** (sure; Q4, Q5). The
  row says "Where a wall is a spline, a printed curve … is asked for itself". The
  body says "a sound edge that refused by a few per cent of ε" now imports. M1 is
  the exception, and no text names it.

## What I ran, and what I did not

Ran, all at the head unless said:

- step-import's unit tests under `build::` and `geometry::` (52) and the
  integration tests whose names begin `a_drilled`, `a_folded`, `a_marched`,
  `a_ringed` and `a_section` (36), slow ones included, at ε 1e-9: green.
- The draws, variants, shuffles and lies above, on the head and, where said, on
  main `fda858234c`.
- 24 mutants. topo's offset tests in `tests/all.rs`. `work.py lint`: green.

Did not run:

- step-import's whole suite, or any test at ε 1e-6 or 1.37e-12. My draws ran
  there, and the PR's tests did not.
- topo's unit tests, geom-brep's tests, and clippy.
- An elliptic cylinder against a spline wall.
- A body with more than six holes in a wall.
- CI's real jobs were skipped on this draft, so nothing hosted has run the head.

## Beside this report

- `probes-and-mutants.patch`: the driver `examples/rv.rs` (draws bodies, exports,
  reads), the neck probe and the mutants.
- `tools/`: `st.py` (reads and judges a STEP file by itself), the scripts that
  make each false or coarse file, and the results of M1. They expect the driver
  built in release, and their paths are those of my machine.
