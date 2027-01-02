# Review: a line against a cone (PR 12440, PR 11982 inside it)

Frozen head `71018560ec12ccea57932ec9e2d0fa75dbbadce5`, read against `b6fe90fbf52ef61a78639ccee5d2b5a96eaf86a3`
("main" below). One full review. Nothing later than that head was read.

## VERDICT: NOT-MERGEABLE-AS-IS

One MAJOR, narrow and with a small cure: at the least ε a root beside the apex is answered up to 489 ε off the
wall, where main refuses. Everything else that was attacked stands or is a MINOR. The form itself is right, no
crossing was missed or counted twice on lines that stay clear of that one defect, and at 1e-6 and 1e-9 no
answer was wrong.

## Findings

### MAJOR

**M1. A root beside the apex is answered off the wall, at the least ε.** DEMONSTRATED. Confidence: sure.
`crates/geom-brep/src/curve_face/line_quadric.rs`, `settled` (called by `cone_roots`).
`settled` steps twice by `C(t)/2g`, and keeps `g = ±√disc` of the first formation. Where a line passes `r` from
the apex and meets the cone again `ℓ` on, `disc` is a small difference of products of `ℓ`, so `g` is off by about
`u·ℓ/r` of itself, and a step that keeps a wrong slope only shrinks the error by that factor. Two are not enough.
Both readers then answer (the edge `Isolated … Inside`), so a boolean gets a vertex off the cone. Distances below
are from the wall and not along the line.

6,000 lines through a point 10 to 1,000 ε from the apex and a point of the wall, ε = 1.37e-12, judged in
70 digits. Main refuses every one of these:

| run | lines | answered more than ε off | worst |
|---|---|---|---|
| under 32 m | 2,866 | 0 | 0.08 ε |
| 32 to 100 m | 721 | 5 | 4.6 ε |
| 100 to 316 m | 725 | 29 | 60.6 ε |
| 316 m to 1 km | 743 | 113 | 120 ε |
| 1 to 3.2 km | 771 | 181 | 454 ε |
| over 3.2 km | 174 | 43 | 489 ε |

The shortest was 48.7 m, 1.26 ε. At 1e-11, 45 of 6,000, up to 65 ε, from 712 m. At 1e-10, one, past the session
box. At 1e-9 and 1e-6, none (worst 4.4e-4 ε). It is well inside the reach (3,470 m), so the refusal does not
cover it, and the PR's "wrong, everywhere: 0" does not hold.

The row is on this branch, in `line_cone_rows`:

```
cargo test -p geom-brep --lib a_root_beside_the_apex_stands_on_the_cone
a_root_beside_the_apex_stands_on_the_cone_at_the_least_eps ... FAILED
66 of 180 lines have a root off the wall, by this many ε: [(0.3, 300.0, 2, -1.1057275032378373e-9, -3.01),
  … (0.3, 1000.0, 1, -2.8045740395141606e-9, -96.9), (0.3, 1000.0, 2, 1.600861300727786e-9, 58.4), …
```

*What was tried*: reading the slope again with the value at each step. Two steps leave 39 of the first 4,000 lines
wrong at 1.37e-12 (99 ε) and 1 of 180 in the row. Three leave none (worst 0.37 ε, both). Three turn
`a_root_beside_a_narrow_cone_is_the_exact_one` red, by 8.1e-12 against 1e-12, for the reason in m2.

### MINOR

**m1. Three rows are red at the head.** DEMONSTRATED. Confidence: sure. All three are the tests' own, and have
to be mended before the merge.
`line_cone_rows::roots_beside_the_apex_are_placed_along_the_edge` pairs the roots with the oracle's in order
("the root 1.00316 lies 6.3e-3 along the edge from the oracle's 0.99683"). With the roots sorted first, and
nothing else changed, it is green. No reader takes an order from the two: see C6.
`window_rows::each_window_source_holds_what_the_band_cannot_read` still asks the 1e-6-deep line at ε 1e-12 to
refuse, for a slack that no longer exists. Its sister in the same file was rewritten for that and this one was not.
The answer there is right (`a_line_cones_shallow_roots_are_answered`), so the leg goes, with its clause in the
row's own doc.

A third is red at ε 1.37e-12 alone: sweep's `a_block_whose_edge_passes_the_rim_beside_its_crossing_builds_clear_of_it`,
which wants a typed refusal at every ε but 1e-9. I reproduced it, and it is a gain, as the author says. The edge's
crossing is placed at −6.8489343e-10 and the exact one is at −6.8484436e-10, 3.6e-5 ε from the wall; main refused it
for `ConeRootSlack`, the meter that went. The row's oracle reads no kernel code. All four
operations come to its volumes within 1e-12 and validate. Its volumes alone would not have shown a crossing put
wrong, as the two solids share none there, so the root is what I judged by. At 1e-6 it still
refuses, so a mended row has to name the least ε with 1e-9 and keep the refusal for 1e-6.

**m2. Nothing in the tree goes red when no root is read again.** DEMONSTRATED. Confidence: sure.
With `settled` returning its first reading, all 62 of the unit's cone rows pass, the sorted
`roots_beside_the_apex…` with them. That first reading is off the wall by more than ε on 435 of 758 two-root
lines at 1e-9 (up to 5,468 ε), so the step this unit's safety rests on most has no row. The one row that notices
a change there, `a_root_beside_a_narrow_cone_is_the_exact_one`, notices one step or three and passes none or
two: its crossing is shallow, its bound of 1e-12 is *along* the line, and what it reads is the last digit (the
residual is about 1e-17 m in every case). `a_root_beside_the_apex_stands_on_the_cone_however_far_the_other_is`
on this branch is the row: green at the head, 148 of its 180 lines off with no second reading.

**m3. Over a box, some of main's answers are lost, and some roots come back far wider.** DEMONSTRATED.
Confidence: sure. `line_cone_quadratic` and `cone_roots`, at `Interval`.
For a line near a generator's direction `A` is near zero, so `−B/A` is a wide box, and each coefficient is then
read about a wide point. Of 5,000 such poses with one input moved by 0.1 ε to 1e-3, the edge lost 124 of the 496
boxes that main answered, though every member drawn of each is answered; 49 of those had a half-width of ε. On
the boxes both answer, 322 of 626 roots on the run came back over ten times as wide as main's and as the members'
own spread, at worst 102 m against 6e-10 m. In the three other families it is 5 to 14 of 1,251 to 3,030 answers, and
there the new box is as often the narrower. It is sound: nothing answered on a box lost a member's root. It is a cost
at `Interval` that the PR does not say.

**m4. Past the reach a body is not told that it is the kernel's limit.** DEMONSTRATED for an edge. Confidence: sure.
`crates/topo/src/boolean/reduce.rs`, the map of `CrossWhy` (`PoseRefusal::KernelLimit` to `WhyReading::Limit`, old
code that this refusal now arrives at), and `crates/topo/src/solid_contain.rs`, `cone_door`.
The two readers of geom-brep type it, and there it ends. A boss of 1 m whose side moves 2e-7 a metre, at 1e-9,
less a block buried 0.7 m inside it, refuses `CurvedPierceUnsupported { trim: None }`: "an edge … touches or
crosses a face … Recourse: move the geometry". It touches nothing, and moving it does not help. With the
question switched off the same cut builds, with the right volume. A ray's reader maps the limit to
`RayFault::Graze` by `map_err(|_| …)`, so such a query can only end as "each ray grazed". That
half is by inspection (likely): no point tried on an upright boss past the reach failed, and a leaning one would not
build there.
The PR's sentence "each refuses as a limit of the kernel" holds for the functions and not for what a user reads.

**m5. What main answered past the reach is lost, and the PR does not count it.** DEMONSTRATED. Confidence: sure.
Its table says "apex within the reach", and its "Lost: 0" stops at 0.02° of draft on a 1 m boss. At 1.37e-12 a
1 m boss whose side moves 2.5e-4 a metre (0.0143°, apex 4 km off), less a square hole down through both caps: main
builds it (2.980807321 m³, valid), and this refuses. The same at 2e-4. The holes' edges stand 0.7 m clear of the wall.
By lines: of 80,000, 130 edges and 35 rays refuse for the reach alone, all at 1.37e-12, main right on every one.
The reach is a length, so a 10 m radius is past it at 0.16° (by arithmetic, not run). At 1e-9 it takes 4e-7, and
main refused the same two cuts there. I do not rank it MAJOR: the refusal is asked for on purpose,
and main refused most point queries on the same bodies. But the body should say it, and a clearance of 0.7 m
needs no root.

### NOTE

**n1. How near a clear run may come depends on its length.** Confidence: sure. `cone_stand_off` divides by
the greatest factor over the run, so a run from beside the apex out to a far place is read clear by the residual
shrunk by `f_min/f_max`. Lines parallel to the wall, 20,000 drawn: 1,363 clear runs refuse, 450 of them over
20 ε clear and 24 over 1,000 ε, the farthest 10,143 ε. Main refused every one, so nothing regresses. PR 11982's
"two roots or a miss" reads as if a clear parallel line were always answered.

**n2. The nappe's early answer can be dropped with no row red.** Confidence: likely.
`place_crossing` (not touched here) with `OffNappe` never returned: 60 rows of topo and 32 of sweep
stay green, the far-nappe rows of both among them. The face's trim places such a crossing outside by itself, so I read this as a second guard and not as a hole.

## The claims

| | | |
|---|---|---|
| C1 | the form | **stands (executed)**. By hand: `ρ² = \|o + d⊥s\|²`, `h` linear, so `A`, `B`, `C` are the exact quadratic, and `G` at the vertex is `−disc/A`. Against exact rationals and 70 digits on some 300,000 poses, half-angles 1e-7 to π/2 − 1e-4, runs of 1 mm to past 1 km, apexes from on the run to past the reach |
| C2 | a root stands on the wall | **falsified** at ε ≤ 1e-11: M1. At 1e-9 and 1e-6 it stands, worst 0.28 ε |
| C3 | nothing missed, nothing twice | **stands (executed)**, M1's lines apart. Steep through both nappes, near-tangent, along a generator, through and beside the apex, ends on the wall, beside the wall: 301,000 lines by edge and ray, no root missed, extra or on the wrong side |
| C4 | no charge is owed | **falsified at one reading**, `settled`'s slope (M1), which is where the room is least. Elsewhere it stands (executed): 18,000 lines with the apex at 0.2 to 0.98 of the reach and the run 7 to 13 ε off the wall put each rung's threshold out by at most 0.32 ε (the depth, at 1e-9), against the 9 ε between the band's edges. One touch was answered at 1.0015 ε |
| C5 | past the reach it refuses, nothing else does | **stands (executed)** for the two doors: no run inside the reach was refused for it. That an undecided one refuses, and a box: read only. "Typed as a limit, and told apart from a degenerate shape" is **falsified** at a body: m4 |
| C6 | the ray | **stands (executed)**, M1 and m5 apart. No ray inside the reach that main placed is refused or placed otherwise |
| C7 | what newly refuses is within 11 ε | **stands (executed)** inside the reach: 80,000 lines and 20,000 beside the wall found no new refusal of a clear run. n1 says what it does not cover |
| C8 | over a box | members held: **stands (executed)**, 26,000 boxes, 5 members each. "Does not widen an answer main gave": **falsified**, m3 |
| C9 | the README's sentences | **stands (read only)**. They say what the code does, and the *Not yet* still names the other readings from an apex |
| C10 | the rows can go red | **falsified for one**: m2. The table is below |

**The order of the two roots** (asked during the review). Main already gave both orders: of 3,006 two-root answers
in one draw, 1,247 were descending, and now 3,233 of 5,689 are. So no reader could have leaned on it. The ray's
`carrier_roots` and the partial cone's arm take each root alone, with its side read at the root
(`RootSide::Cone`, `root_outward`), unlike the wall's and the sphere's, which do zip the two with a sign. The
edge's roots go through `line_method` into `cross`, which places each and then inserts by a decided order
(`CrossRead::Order`). Every one of those 5,689 answers was right in both orders. The sign that turned over is
`A`'s, and `place_crossing`, the lead and the graze were read for it: `disc/|A|` and `|A|` do not see it.

## Planted defects

geom-brep: 62 rows of `line_quadric`, `cone_one_way_rows`, `cone_end_rows`, `cone_run_rows`, `one_form_rows` and
the shallow-roots row. topo: 60 cone, face-reading and ray rows. sweep: the 20 changed or new rows.

| Planted | Caught by |
|---|---|
| the quadratic formed from the apex again | `the_one_root_of_a_drawn_run_is_where_the_exact_form_changes_sign`, `the_cones_quadratic_rounds_at_the_apexs_distance`, `a_root_beside_a_narrow_cone_is_the_exact_one`. topo and sweep: none |
| the vertex not held to its run | the first two of those, `a_box_about_a_parallel_line_reads_as_its_members`, `a_lead_in_the_band_is_left_open_behind_the_test_a_split_shows`, `a_short_edge_near_a_generators_direction_has_its_root`; sweep's `a_disc_that_a_symmetric_ring_cut_free_is_cut_again` and `two_facing_cones_on_parallel_axes_build_every_op_in_either_order` |
| the root not read again | **none** (m2) |
| read again once | `a_root_beside_a_narrow_cone_is_the_exact_one`, by its last digit (m2) |
| the refusal past the reach dropped | `a_line_past_the_reach_of_the_apex_is_a_kernel_limit` |
| the depth undivided; divided by the factor alone | `a_line_near_a_generator_and_just_off_the_cone_is_decided`, `a_root_beside_a_narrow_cone_is_the_exact_one`, each |
| the depth divided by `\|A\|` alone | **none** |
| the far nappe let in | none of those run (n2) |

**The changed rows.** `a_ruling_through_a_box_corner_edge`, `curved_copy_against_itself` and the facing cones
asked for main's refusal and now ask for the body, each against a volume of its own: stronger than they were, and
red if the one-way rung goes (read: each was a refusal on main). `window_rows`'s shallow roots: now 1e-12 against double-double, good. `one_form_rows`:
a sign and a signature, the same question. `bool2_r1_probes`' generator-parallel row is **weaker**: it was written
to be red if a degenerate quadratic were answered, and now asks the three verdicts alone, which a door that grazes
all such rays passes as well. `cone_one_way_rows` carries what it gave up.

## Deviations from the rows that the unit closes

- **SILENT**: past the reach a body refuses as an unread crossing, and a ray as a graze (m4).
- **SILENT**: the lost boxes (m3), and the clear runs past the reach (m5).
- **Reported**: the deleted far-stated line; the three runs at 10.4 to 11 ε; the bars that still refuse.

## Style

Questions exercised: Q1 to Q8. The three that matter most are marked **(!)**.

- **(!)** `line_quadric.rs:1066` and `:2248`: the lead's doc and its row both say that the quadratic is centred
  about the apex's foot. That was main's centring. This unit moved it to the vertex held to the run, so the reason
  given for the lever is gone and only the lever is left. The comment in `pose.rs` over the lever ("its reach from
  there") has lost its "there" the same way. Q4, Q5. sure
- **(!)** `line_quadric.rs:736` (`settled`): the doc says a root is right "to the digits that `g` has" and that the
  second step cures what `g` lost. It is the argument that M1 falsifies, given as a reason and with no bound: how
  many digits `g` has is the whole question, and no comment, row or PR sentence measures it. Q2, Q6. sure
- **(!)** PR body, "Judged": 19,584 lines and a battery of 45 stand behind the claim of no wrong reading, and no
  file in the tree can take them again. `the_cones_quadratic_rounds_at_the_apexs_distance` judges the
  coefficients and never a settled root, which is how m2 went unseen. Q3, Q6. sure
- `line_quadric.rs:1070`: "how deep the vertex stands in the cone" holds for a line that is steeper than the wall.
  For the other sign of `A` the vertex stands outside, between the crossings of two nappes. The code is right (it
  takes `|A|`), the words are for half of it. Q5. likely
- `line_quadric.rs:1186` (`cone_factor`): "the most that the quadratic exceeds the residual by" names a
  difference. It is a factor in metres, as its next sentence says. Q5. sure
- `line_quadric.rs:1180`, `:1005`: the order of the roots is a comment beside a zip of slopes, and
  the enum says "unordered" while `WallRoots::Two`, beside it, says "ascending". m1's first red is a reader of this
  file taking the one for the other. Two sibling types with one shape and two promises invite it. Q1, Q8. likely
- `docs/predicate-dimension-audit.md`, the lead's line: "levered by the run's length". The code levers by the
  reach from the apex's foot, and the row's whole subject is that the two differ. The line was edited here for its
  sign. Q4. sure
- `solid_contain.rs`, `cone_door`: the doc lists a tangency and a line along a generator as what grazes. The
  third thing that now does, the kernel's limit, is not in it. Q5. sure
- `implicit.rs`, `apex_within_reach`, and `pose.rs`, `within_reach` with `STORED_FRAME_REACH`: two readings of "is
  this apex too far", one by the band's rounding reach and one by the session box's diagonal, in one crate, with
  neither doc naming the other (`pose.rs` names the row that would hand the run's own reach down). Q1. likely
- `line_quadric.rs:7`, `solid_contain.rs:3548`: a line of 130 characters left in the middle of a wrapped doc, after
  an edit. Q8. sure
- `line_cone_roots`: main's `slack` is gone from the signature, but the reader still builds a `Cone` with a frame
  it says has no meaning, to hand to the two readers that ask for one. It costs a doc paragraph to excuse. Q7.
  unsure
- `bool2_r1_probes.rs`, the row's new doc: "a ray along the wall grazes and the next answers" describes a path
  that no assertion of it looks at. Q2, Q3. sure

## Rubric

- **Idiom and structure: 4.** One form, one vertex rule, and a charge with its meter, windows and bound deleted.
- **Test quality: 3.** Strong exact rows for the one-way rung and the coefficients; the re-reading has none, and
  three rows are red.
- **Doc and comment honesty: 3.** Most is exact and plain; three sentences still describe main's centring, and
  `settled`'s reason is not true at the least ε.

## Executed, and read only

Executed, all on the frozen head unless said, by an oracle of exact rationals and 70 digits:
- 301,000 lines by edge and ray for misses, extra roots, sides and distances; 6,000 more at each of four ε for M1,
  and 7,000 under the re-reading variants.
- 100,000 lines and 20,000 beside the wall against main's own build, for C7 and m5.
- 18,000 lines at the far end of the reach, for the room (C4). 26,000 boxes, each with five members, against main's.
- Nine planted defects, over 62 rows of geom-brep, 60 of topo and 20 of sweep (three of the nine: the apex's form, the
  vertex free, the far nappe).
- 2,113 of geom-brep's 4,573 library rows, until stopped for time: the two reds of m1, and one of main's that is
  filed (`two_arc_held_ellipses_through_one_point_meet`). A fourth red, `a_wild_crossing_is_refused_or_its_bound_holds`,
  was green when run alone; I did not find out why, and it reads no cone. `an_hourglass_touches_at_the_apex_alone`
  in sweep is red, and filed on main.
- Bodies: five operations and five points on six bosses at two ε, four of the six on main too; three points of a leaning one.

Read only: C9, the boxes of C5, PR 11982's `past_a_bound` and `cross.rs`, the closed rows, the other changed docs.
Not run: the slow rows as a set and the 216 bodies (the author's), a ray's refusal past the reach at a body, and anything of the unit at a later head.
