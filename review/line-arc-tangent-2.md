# Review: `embedcorner/line-arc-tangent`, PR 11495 (reviewer 2)

**Frozen head reviewed: `94e68ad5b376191526eb2754c35bdece31018780`.** Review tier: FULL.
Read first: `docs/prompts/reviewer-style-lane.md`, `CLAUDE.md`, `work/embedcorner/program.md`, the three rows,
Ev's "Decided" section (PR 9070), the PR body, the implementer brief `briefs/line-arc-tangent.md`, and the diff
`origin/main...94e68ad5b37` (merge base `2c82a2e543b`).

**Verdict: APPROVE-WITH-FIXES.** The reader's certificate holds up: a sampled falsifier over 12 000 random
cylinder, sphere and torus cells found no `Within` that the plane dips through, and claim 1 holds ask by ask at
both ε. The fixes needed are to the tests and to one finding. Three of the Taylor bound's load-bearing terms are
pinned by no row. No test reds if the producer is unwired. And `Cross` has a by-inspection hole at a horn.

## Probes run (all MEASUREMENT ONLY branches of this review)

| branch | head | run | what | result |
|---|---|---|---|---|
| `embedcorner/review-line-arc-tangent-2-probe-reader` | `d15308f4278` | 51951033471 | topo, the reader under six mutants: the lane's four reader rows, and a sampled falsifier | superseded by the next run (its shrink moved the side; see claim 6) |
| same | `468ea48b031` | 51952178701 | the same, the refused cell shrunk with its side kept, 12 000 trials | read below |
| `embedcorner/review-line-arc-tangent-2-probe-unwired` | `9b14f698324` | 51955813585 | topo `into_corner` rows and sweep's part-turn torus test, with `into_corner_errors`'s call in `validate.rs` behind `black_box(false)` | **11/11 pass** |
| `embedcorner/review-line-arc-tangent-2-probe-main` | `e16b2255445` (the lane's main+instrument) | 51952280430 | sweep, `a_box_along_a_tangent_wall_beside_a_falling_side` at ε 1e-9, on main | **cancelled unread**: pending 80 min in the queue, never started |

I read these lane runs' job logs and compared them ask by ask, by position:
- on main `2c82a2e543b` plus the instrument: 51923193800 (ε 1e-9) and 51923195664 (least ε);
- on the lane's first two commits: 51926498920 and 51926500836;
- on `61798a40105`, which is `84cc66915d6` plus the instrument: 51939574737 (least ε) and 51939572458 (ε 1e-9).

The head differs from `84cc66915d6` only in `boolean/mod.rs` words and the torus test.

**The reader falsifier.** The module is `crates/topo/src/injective/review_probe.rs` on the probe branch. Each
trial builds the following:
- a carrier through the origin, or within `δ ≤ 3e-9` of it: a cylinder, a sphere, or a torus at a random tube angle
  (both its convex and its saddle half);
- a plane `G` through the origin holding a random tangent `t` of the carrier and leaving it across at a random
  first-order angle;
- a random cell about the vertex, the side through it along `t`, sometimes with the vertex up to 1e-6 behind the
  side, and both axes;
- a random `toward`;
- the stored vertex wobbled by 1e-13.

Where `beside_into_corner` reads `Within`, `σ·ψ` is sampled in f64 on a 49×49 grid, and more densely toward the
vertex. A violation is a sample below `−band.zero()` (1e-9).

| mutant | Within / Split / Refuse / None | violations (worst past ε) | lane rows red |
|---|---|---|---|
| none | 1657 / 411 / 3972 / 5960 | **0** | none |
| `H_ab` dropped | 1667 / 401 / 3972 / 5960 | 0 | `cross_rate_not_one_sign_splits` |
| `½H_bb·b` dropped | 1678 / 390 / 3972 / 5960 | 1 (7.1e-4, torus saddle) | `cross_rate_not_one_sign_splits` |
| `b⁻` (rounding behind `c`'s line) dropped | 2373 / 544 / 3123 / 5960 | **701 (9.4e-7)** | **none** |
| `ψ(c)` dropped | 1727 / 435 / 3878 / 5960 | **70 (8.8e-9)** | **none** |
| `H_aa` read at the point, not over the hull | 1690 / 378 / 3972 / 5960 | **3 (9.9e-7, torus)** | **none** |
| `C` read at the point | 1692 / 376 / 3972 / 5960 | 1 (7.1e-4) | `cross_rate_not_one_sign_splits` |

## Claims

1. **HOLDS** (DEMONSTRATED, sure, on the junction file). I compared the asks ask by ask, by position, for main
   against the head's logic. At least ε (51923195664 against 51939574737) and at ε 1e-9 (51923193800 against
   51939572458, the run the brief asked me to read, which has landed), the only asks that move are the 20
   `Uncertified Departure` at `24v1`/`25v1`, each to `Embedded`, 4 for each pair: `6v1` against `14v5`, `12v3`,
   `9v3` and `10v5`, and `4v3/6v1`. Every other ask of the three tests keeps its verdict and pair, and no log holds
   the string `Crosses`.

   The fourth test in the file, `a_box_along_a_tangent_wall_beside_a_falling_side`, reads 382/382 `Embedded` on the
   head, but no main run read it. My main probe for it sat 80 minutes in the queue without starting, and I cancelled
   it, so the fourth test's main-against-head comparison is **unmeasured**. The head's 382/382 `Embedded` gives
   nothing to move away from on that test, unless main refused there and the head now certifies wrongly.

   Beyond this file the claim is unmeasured. The census door is asked by no suite test, so a green suite says
   nothing about verdicts (see MINOR-4).
2. **HOLDS** (DEMONSTRATED at the function, sure). `toward` enters only as `σ`, as the required sign of `g_b`, `C`
   and `H_aa`, and as `beside_contact_and`'s `toward`. A `Within` is a bound on `σ·ψ` for whatever `σ` was asked,
   and `Zero::None` pieces are signed either way by `sign_on`. The falsifier draws `toward` at random and finds no
   violation in 1657 `Within`.
3. **HOLDS** (DEMONSTRATED, sure). This is the mean-value form of Taylor's theorem about `c*`, the vertex's
   projection into `G`'s chart (any centre in `c`'s box serves). The segment from `c*` to any point of the cell lies
   in the chart hull, `Φ` is affine, and `Psi::second(.., still)` with zero acceleration is `Hψ[v,v]`. The quadratic
   bound `−g_a²/(2|H_aa|)` and the `b⁻·|C|` bound follow. With all terms in place, zero violations.
4. **HOLDS** (by inspection, sure). This is polarisation, `4uᵀHv = (u+v)ᵀH(u+v) − (u−v)ᵀH(u−v)`. The two enclosures
   are each taken over the whole hull and subtracted as intervals, so the result holds `H_ab(ξ)` for every `ξ`,
   wider than needed but sound. Dropping it reds the lane's cell row. The falsifier found no violation for this
   mutant: the carriers' Hessians rarely make the cross term decide.
5. **HOLDS** (by inspection, sure). From `geom::Surface::deriv_u`/`deriv_v`, the chart normal `du×dv` is
   `frame.axis()` for a plane. For a cylinder, a sphere and a torus it is the outward radial. That is `∇ψ` of
   `implicit_of`'s distance-less-radius carriers. `toward_of` turns by `FaceSense` alone. The cone is excluded at
   `into_corner_apart` (`injective.rs:4087-4093`). A plane `F` is admitted but cannot certify (MINOR-4).
6. **HOLDS** (DEMONSTRATED at the function, likely). The point's refusal includes `beside(gb)`, which carries `b⁻`,
   the cell rectangle's overhang behind `c`'s line. My first run shrank a refused cell about the vertex and moved
   the side with it. That turned 137 of 1978 refusals `Within`. With the side kept on the edge's line, as every cell
   presents it, 0 of 3972 do.

   So the claim rests on the side's coordinate being the edge's, the same in every cell holding the point. That
   holds for `Zero::Through` and `Zero::Point` sides (the face's clips), and the docs should say so.
7. **FALSIFIED in one shape** (BY-INSPECTION, likely; MINOR-1). The argument needs `G` to run off `e` at first order
   beside the vertex. A horn does not: a `G` whose corner at `v` is `e` and an edge tied to it.
8. **HOLDS** (by inspection, sure). `bend_off` maps `Ok(Zero)` at both bounds to `None` before `crossing`, and
   `side_of` returns `None`. No fact is kept, so `into_corner_apart` finds none and returns `None`.
9. **HOLDS** (by inspection, likely). `IntoCorner` names only an edge, its end, a face and a material side:
   - `Tier3Facts::moved` and `turned` clone it unchanged, and the mirror keeps edge parameters
     (`rest_facts.rs:548`);
   - `graft_in` re-keys its edge and face.

   The rows' mirrored pose exercises `bend_off` and `crossed_by` on mirrored vectors only. No row compares a moved
   body's kept fact with a fresh read (Style S3).
10. **HOLDS as stated** (by inspection, sure). With no fact the arm returns `None` at `injective.rs:4083-4085`, and
    the order is main's. With a fact it pre-empts every later arm, even where it cannot read the piece
    (MINOR-4).
11. **HOLDS** (by inspection, sure). `InBand` carries the `Indeterminate` of `IntoCornerBend`/`…Straddle`, sized as
    "curvature difference" (`validate.rs`, `INTO_CORNER_BEND`), naming vertex, edge and face. The lever `below` is
    the least of the three extents from below, and `above` the least of the reaches. A side is acted on only where
    both agree, so it is decided at `below`, no longer than the shortest. Pinned by the lane's m10b row.
12. **HOLDS** (DEMONSTRATED, sure). The main runs 51923193800 (1e-9) and 51923195664 (least) hold no `Crosses`.
    Their verdicts are 414/346/346 `Embedded`, with 40/6/6 refused, and every refusal is `Uncertified Departure`
    or `TangentContact`.
13. **HOLDS for the round** (by inspection, likely). In the round fixture, the cap's vertical line edge leaves the
    `(1, 0.8)` vertex tangent to the torus. Turned, the face's corner is the 270° complement and holds that line. The
    line bends to the turned face's material side, and the end plane leaves it toward the axis, the other side, so
    the check reads `Cross`. That is true: the rest of the meridian circle runs through the end plane's interior
    (`(0.8 + 0.2cosθ, 0.8 + 0.2sinθ)`, θ ∈ (−90°, 0), is inside the profile). I did not walk the other five
    fixtures. The test cannot show that any `Cross` is found (Style S2).

## Findings

### MINOR-1 (BY-INSPECTION, likely): `Cross` can be raised on a valid body where the edge's face is a horn at the vertex

`crossed_by` (`tied_vertex.rs:1105`) fires on `G`'s first-order leaving direction `w = n_g × travel` alone. Claim 7's
proof needs `G` to reach `F`'s carrier: at arc length `s`, `e` is `|k|s²/2` behind `F`, and `G` must run
`|k|s²/(2|w·n|)` off `e` to cross. A face with a positive corner angle at `v` runs `O(s)` off `e`. A horn does not.
A horn is a `G` whose corner at `v` is `e` and an edge `e′` tied to it, kept as a `TiedVertex`. It runs only `c·s²`
off `e`, so it crosses only if `c > |k|/(2|w·n|)`.

Concretely, take the form-2 shape the departure row measured on the inflection ruling: a horn's line tangent to a
cylinder `F` at the vertex, inside `F`'s corner. Let the horn lie on the cylinder's centre side, in a plane square to
the axis, so `w ∥ n`, and let its arc's radius exceed the cylinder's. Then both of the horn's edges bend to the same
side of `F`, the horn lies off `F` but at `v`, and `crossed_by` still reads `Cross(G)` for the line edge.

No measured body has this shape: the inflection ruling's horns lie on the other side. `crossed_by` should stand down
where `G`'s corner at `v` holds a tie with `e`, or read the horn's width one order down. The PR's claim 7 text should
then state the premise.

### MINOR-2 (DEMONSTRATED, sure): three load-bearing terms of the reader's bound are pinned by no row

In `beside_into_corner` (`injective.rs:4192`), dropping any of three terms lets the reader certify `Within` on a
plane that dips past ε:
- the overhang `b⁻` behind `c`'s line (`:4242`), up to 9.4e-7 past ε;
- `ψ(c)` (`:4228`, in `beside`), 8.8e-9;
- reading `H_aa` at the vertex rather than over the hull (`:4230`), 9.9e-7 on a torus.

All four of the lane's reader rows pass under each of these mutants (run 51952178701, table above). The rows put the
vertex exactly on its side and on the carrier, on a cylinder whose curvature along the edge is constant, which is why
they cannot see them.

The PR's mutant table lists m7, m8 and m9 for the reader and none of these. This is the class "an assertion that gets
easier as the thing gets worse" (style Q3). Each term is what makes a stored vertex off its edge or off `F`, or a
varying curvature, safe. Where else to look: `contact_depth`, `corner_within` and `tied_parted` take the same `beside`
and hull terms. I did not mutate them.

### MINOR-3 (DEMONSTRATED, sure): no test reds if the producer is unwired

Nothing in the tree reads a kept `IntoCorner` off a body:
- `git grep` finds the type only in its producer, `rest_facts.rs` and the reader;
- the producer rows call `bend_off` and `crossed_by` on vectors;
- the reader rows hand `toward` in;
- the PR's own m1 note says the inflection test "passes either way";
- the torus test's new assertion is `found.contains(&outside) && rest.all(crossed)`
  (`a_torus_is_claimed_once.rs:786`), which an empty `rest` satisfies.

So deleting `into_corner_errors`'s call (`validate.rs:10847`) reds nothing. The selection guards (rise, the tie
guard, inside, bounds), `graft_in`'s re-keying and `Facts`' copy (`injective.rs:1516`) are pinned only incidentally,
by m2 and m3 making other rows red. The brief asked for fact rows in `crates/topo` at both scalars and in the
program's poses. These are at the vector level, not the body level.

Demonstrated: with the call behind `black_box(false)`, all ten `into_corner` rows and the torus test pass (run
51955813585, 11/11). The inflection junction test passes either way, per the PR's m1 note.

### MINOR-4 (BY-INSPECTION, likely): with a kept fact, the arm pre-empts every later arm, even on pieces it cannot read

`into_corner_apart` sits before `cut_apart`, the stuck checks, `tied_apart` and the graph arms (`injective.rs:26258`).
Once a fact names the pair and `F` and `G` are of the admitted kinds, it always returns `Some`. A piece it does not
read gives `Split`, at any depth and in every smaller cell holding `v`:
- the catch-all `_ => Depth::Split` (`:4127`): a `Side`, `Past`, `Corner` or `Curve` zero, or a `Through`/`Point`
  zero at another vertex;
- an unsigned `Zero::None` piece.

So a pair that one of main's later arms certified at such a vertex now halves to the floor and refuses
`Uncertified`, a verdict move from `Embedded` the junction measurement would not see.

A plane `F` is the sharp case. `ψ` is affine, so `H ≡ 0`, and the arm can never certify a through-vertex piece.
Wherever `g_b` reads toward, it refuses `TangentContact { NotOneSign }` at once (`beside_contact_and`), and no row
has `F` a plane. Elsewhere the arm already hands on with `None` where it is not the reading (the `g_b` check, the
kind checks). `Split` on an unread piece is a choice the PR does not argue.

### NOTE-1 (Ev's ruling; the orchestrator's call): `InBand` at tier 3, and nothing at a Zero bend

Ev: "A bend inside the band refuses, naming the contact." `InBand` is a tier-3 refusal naming vertex, edge and face,
and is sized and ranked by its margin. That is the ruling's letter for a bend the band leaves undecided at a bound,
or that straddles the two bounds.

A bend that reads `Zero` at both bounds is a decided coincidence: the edge stays within the zero band of `F` along
the shortest of its and the corner's sides, so it lies along `F`. It is not an undecided bend, so I read it as
outside what the ruling's sentence decides rather than against it. It keeps no fact and refuses nothing, so the
question reads it as on main.

The four valid rows that refusing it reds are in run 51929195610 (`…-measure-base`, `ed477ddf9c3`):
- `boolean::node_probe_rows::the_bicylinder_built_by_hand_is_a_finished_body`;
- `three_solids_on_one_line::the_plate_joins_an_edge_lying_in_a_face_as_one_body`;
- `a_run_out_along_two_edges_and_back_along_one_chord_builds::three_wedges_on_a_slabs_top_one_past_the_others_start_unite_in_both_orders`;
- `split_through_a_union_pinch::no_tilt_in_the_band_reaches_the_cone_corner_escalation`.

Each is an edge lying in another face. If Ev meant "inside the band" to cover the zero band too, that is Ev's to say.
I would not ask unless a body turns up whose edge reads `Zero` at a short lever and bends off past it.

### NOTE-2 (m4: keep the guard; a row is possible only in a sliver)

`wedge_holds_named` passes `TiedPairs::UNREAD`, reads at first order only, and calls no side along a bound "inside"
(`validate.rs:12036-12066`). So the tie guard (`tied_vertex.rs:1007`) excludes almost nothing the wedge does not
already exclude. That is why m4 reds nothing, and why the audit row can say the wedge's bend rows "are not reached".

The two differ only where `tied`'s lever, the shorter extent from below, leaves the ray undecided but the wedge's,
the side's reach through both bounds, decides it inside. There a tied side would get a fact beside its tie, and a
`Cross` on it would have no argument: its in-corner margin is one order down. Keep the guard. It costs nothing and
states the scope. Either pin it with a vector-level row in that lever sliver, or say at the guard that the wedge's
first-order strictness is the main exclusion.

### NOTE-3: the 1e-9 re-measure has landed

Run 51939572458 (`…-measure3`, `61798a40105`, ε 1e-9) reads 434/346/346 `Embedded` and 20/6/6 `TangentContact`,
ask by ask as at least ε. It also reads 382/382 for the fourth test, which no main run measured; my main
probe for that test was cancelled unstarted (claim 1).

### NOTE-4: `Cross` against a rise that is in band but not zero

The rise is decided `Zero` at `d`'s extent, not exactly zero. If it is nonzero against the bend, `e` lies on the
rise's side for `s < 2r/|k|`, and `G` crosses only past that point, still short of the lever. That relies on `F`
covering its corner's sector out to there, which the corner sides' lengths do not show (a hole in `F` near `v`). This
is tolerance-level and only worth a sentence in claim 7's argument.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8.

The findings that matter most: **S1**, **S2**, **S3** (with MINOR-2 and MINOR-3), and **S6**.

- **S1 (Q3, sure)**: the producer rows' "100 out" pose is the identity: `Affine3::translation(..).transform_vec(v)`
  (`tied_vertex.rs:1756`). The rows take only directions, so it cannot fail, and the doc says as much. It is a pose
  in name only, counted toward "the program's poses". The same class appears wherever a vector-only row is posed:
  look at `tied_vertex::rows` too.
- **S2 (Q3, sure)**: `a_part_turns_torus_face_with_its_bit_turned_is_refused_by_name` went from an exact list to
  `contains(outside) && rest.all(crossed)` (`a_torus_is_claimed_once.rs:775-786`). With an empty `rest` it holds, so
  it cannot show the new `Cross` findings its doc says are there.
- **S3 (Q3, sure)**: the fact has rows only at the vector level (MINOR-3). The function that chooses which sides are
  read is untested on a body: `CornerFace::side_of` (`tied_vertex.rs:990`) with its rise, tie, inside and bounds
  guards. So is `into_corner_errors`'s keep-or-refuse wiring.
- **S4 (Q1, likely)**: `EdgeIntoCornerUnparted { Cross }` is a third spelling of "a face passes through another
  beside where they meet". It sits beside `FaceThroughEdgeWedge` and `BoundaryCrossesItself` (`validate.rs:2655`,
  `:2712`), each `End::Defect`, and the doc does not say why it is not one of them.
- **S5 (Q1, sure)**: the two new row modules each define the same four poses: the same turn axis and angle, the
  same mirror plane. They are `tied_vertex::into_corner_rows::poses` and `injective::into_corner_rows::poses`
  (`injective.rs:4328`). They already differ in what "100 out" means. Look for a third copy in `tied_vertex::rows`.
- **S6 (Q1, sure; disclosed as design question 1)**: `bend_off` re-reads one order down what
  `geom_brep::enters_material_order2` reads for a plane. It is a second home for "an edge's curvature against a
  face", and the one with a band and two levers.
- **S7 (Q7, likely)**: `into_corner_apart` returns `None` after the first orientation's fact matches but the kinds
  do not (`injective.rs:4092`), so the other orientation's fact is never tried.
- **S8 (Q7, unsure)**: the `?` on a later piece (`:4116`, `:4124`) drops earlier pieces' `Split`. In a
  `Zero::Point` it drops side `s`'s outcome when side `t` is not the reading. It fails open to main, but it is
  order-dependent.
- **S9 (Q7, unsure)**: the rise is levered at `d`'s extent alone (`tied_vertex.rs:998`), and the bend at the least
  of `d`'s and the corner's sides (`bend_off`). That is two levers for one contact's first and second order.
- **S10 (Q7, sure, small)**: `at_vertices` is built twice per validation, once by `tied_vertex_errors` and once by
  `into_corner_errors`, though it was extracted to be shared.
- **S11 (Q4, likely)**: DESIGN `[topology.tiers]` item 3 (`docs/DESIGN.md:886-894`) says the side "is kept as a fact
  of the edge (an end …) or of the vertex (a tied vertex)". `IntoCorner` is a third kind of vertex fact and not a
  tied vertex. That clause re-wording can land with this change.
- **S12 (Q6, likely)**: the arm's disclosed narrowings carry no `work/` row: a cone `F`, a spline `F`, `G` other
  than a plane, and a plane `F` that cannot certify (MINOR-4). Neither does "the owners may prefer the old exact
  list" for the torus test.
- **S13 (Q2, unsure)**: the module's "What is not read" paragraph is now one 11-line sentence of four cases
  (`tied_vertex.rs:25-38`), and a list would make each findable. Its "the embedding question refuses its pair naming
  the vertex, as before" is true only as the departure's floor refusal.
- **S14 (Q5, sure)**: `Facts::into_corners` says "of this face or another", and the reader reads only facts whose
  face is the separator's. That is fine, but `Facts::new` copies every vertex's facts into both faces' `Facts`.
- **S15 (Q8, sure)**: this PR grows the head of `first_order` (`injective.rs:26252-26258`) and the departure-arm
  list by one arm, with its own paragraph each. The docs were kept in step. Noted only for Q8's "a header that grew
  by one section for each".

## Corrections to the dispatcher's claims

- Claim 1's pair `6v1`/`4v3` appears in the log as `4v3/6v1`. The lane's table already says so.
- Claim 7 needs a premise: `G`'s corner at the vertex is not a horn with `e` (MINOR-1).
- m4 is not purely a scope guard that "carries no soundness". It is nearly redundant with the wedge reading, but
  where it is not, it is what keeps a tied side's `Cross` from being raised unargued (NOTE-2).
- The PR's mutant table is not complete for the reader. The `b⁻`, `ψ(c)` and hull-`H_aa` mutants are unpinned
  (MINOR-2).

## Time

- Build slot: 0 (no local build; the slot was busy throughout, so I executed on hosted CI).
- Building: 0 locally.
- Waiting on hosted CI: about 1 h 45 min (12:45 to 14:30 UTC), most of it queued. One run (51952410074, slow)
  was cancelled and re-run unslow, and one (51952280430) was cancelled unstarted after 80 minutes.
- No target dir was created.
