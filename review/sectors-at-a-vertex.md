# Review: `embedcorner/sectors-at-a-vertex` (PR 9515), first review

**Head reviewed:** `a9ec510863566318b71ab21e6ed2825d9472f7e7` (base main). The
unit froze at `c0e6f717e0`; the two first-parent commits since are merges of
main, and they change nothing of the unit's in `injective.rs`,
`rest_nested_strut.rs` or its filed rows (checked by diff).

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. 3 MINOR, 7 NOTE.

The cut is sound as far as I could push it: the argument holds step by step,
a sampled fuzz of my own over 3,446 presented corners found no face point
outside the region beyond the conceded start, and a grid of 432 sectors against
the horn found none parted over it. What I would not merge without a second
look is around the cut, not in it: the body row neither compiles nor passes on
the gate it is meant to unblock, and the main remainder (the unit's own shape,
as built, at `Interval`) is filed with a diagnosis my trace does not bear out.

## What I ran

All probe branches are `embedcorner/review-sectors-at-a-vertex-probe-r2-*`,
measurement only. None of the earlier attempt's branches was used.

| probe | what | result |
|---|---|---|
| local, `cargo test -p topo --lib -- injective::` at head | 688 rows of the tree and 2 of mine | 690 pass |
| local, mutants A to I (table under Claim 1 and 2) | each against the same 690 | see the tables |
| `-r2-fuzz` (`0ba35cd168`), local | my two rows, below | pass |
| `-r2-gate-base`, run 50490433188 | `embedgate/main-into-gate-1217` alone, the witness | witness **red** ("pinch first: true: the union builds") |
| `-r2-gate`, runs 50490390665, 50491539914, 50493031028 | the same merged with the frozen unit `c0e6f717e0` | first run: **does not compile**; patched: witness **green**, body row **red** |
| `-r2-merge16`, run 50490436039 | head merged with PR 9516's head `3292b18592` | 724 of 724 pass |
| `-r2-trace`, run 50490840533 | a print at the reading at a vertex alone, two `Interval` cells of the body row | see Claim 6 |
| `-r2-census-fast`, run 50496662544 | a panic where the cut is made; `topo` and `sweep`, fast set, default ε | 3 of 8,365 red, all three this PR's rows |
| `-r2-head-c`, run 50493948448 | head, `topo` and `sweep`, fast set, ε 1e-6 | 8,365 of 8,365 pass |
| `-r2-head-d`, run 50493950421 | head, same, ε 1e-12 | 8,364 pass, 1 red |
| `-r2-main`, run 50495789746 | main `abb3fa742a`, that one row, ε 1e-12 | red there too |
| `-r2-mut-h`, run 50493960238 | mutant H against `injective::` and `rest_nested_strut::`, slow set in | 1 red: the sweep body row |

Two runs did not give a result and are not relied on: `-r2-head-b` (ε 1e-6
with the slow set in) was killed by the runner 10 minutes into the test step
with 488 of 10,258 rows run, and `-r2-head-a` and `-r2-census` (the same shape
at ε 1e-12 and with the census panic) were still running when I wrote this and
I cancelled them. So **the slow set is covered at ε 1e-6 and 1e-12 by nothing
of mine** except the PR's own body row. That is the blind spot of Claim 4
below.

## Claims

### 1. The cut region holds the face's whole part of the cell: HOLDS (confidence: high)

By inspection, each step:

- **`leaves_line` decides over the whole of `R`, not at a sample.** The guard
  calls it with the uncut `reach`. `walk_from_vertex` (`injective.rs:15991`)
  reads every piece of `O` that meets `R` on enclosures: each is one of a run
  of consecutive pieces from the vertex with the rate on `x` strictly one
  sign, a piece that comes back into `R` after the run left is `Unread`
  (`gone`), a decided negative is `Unread` or `Reflex`. So `O ∩ R` is an arc
  strictly monotone in `x` from its start.
- **Nothing else is in reach.** `corner_beside` reads the walls from the
  boundary's geometry over `R`'s ball and the cell's (`Local::of`), so an
  inner loop, a third edge at `O`'s far end `F`, or a second edge at `V` is a
  wall beside and guard (2) keeps the reach. The one case that passes guards
  (2) and (3) with a second vertex inside `R` is a face of two edges, where
  `F` is `E`'s own far end (`corner_reach` admits `far_o`, so `second` is
  `None`): there the face lies between the two ends of `E` and the cut
  removes nothing of it.
- **"Connected without crossing a boundary" where `R`'s part below the line
  is empty or thin.** The doc's sentence ("that part meets `R`'s part below
  the line") fails as written when the cell lies wholly on the face side
  (`y.0 = 0`, the below part empty). The conclusion still holds, by the
  existing reading's own step 3: the cut part is the closed rectangle
  `[x.0, vx) × [0, y.1]`, which contains the line's continuation past `V`,
  and that continuation is outside the face by the small-disc argument at
  `V`, whatever the cell. Recorded as a NOTE (N2) on the wording.
- **The conceded start.** `O`'s start is admitted within the band of `V`
  (`on_vertex`), so it can sit at `x = vx − δ`, `δ` up to the band, and the
  face then pokes into the cut part. Because `x` is strictly increasing
  along `O` in `R`, every such point lies within `δ` of the kept region,
  however steep the corner: the excess is bounded by the band in metres, the
  same size as the concession the reading already makes below the line. My
  fuzz measures it: with the start placed `1e-10` before `V` the cut is made
  and the worst sampled point is `1.00007e-10` outside the region. So it is
  a concession, in a direction the reading did not concede before (N1).

Demonstrated:

- `r2_probe_every_sampled_curve_point_lies_in_the_region_read_alone`
  (`-r2-fuzz`): 6,000 random line and arc corners at a vertex alone through
  `present_plane_corner`. Headings from 0 to π with a ladder about the right
  angle, radii 0.02 to 30, both bends, spans to 6 rad, the line leaving `V`,
  arriving at `V`, and leaving it on a reversed carrier, the start shifted by
  up to `1e-9` either way, cells that end at `V`, pass it by `1e-12` to
  `0.05`, lie wholly above the line, and reach `1e-9` to `0.3` forward.
  3,446 were presented, 1,395 of them cut with the cell's hull strictly past
  `V`. No cut at a heading past a right angle. Worst sampled point of `O`
  off its region: `1.0e-10` m, the shifted start.
- Mutant A (guard 1 dropped) reds that row and the four the PR names.
  Mutant E (the guard's sign flipped) reds seven. So the row can fail.

I found no input that passes all three guards and reds
`every_sampled_face_point_lies_in_its_quadrant` or my row.

### 2. `Point(XLo|XHi, YLo, V)` is the right zero in both orientations: HOLDS (confidence: high by inspection; thinly pinned)

`vertex_first`: `vx = 0`, the kept span is `(vx, x.1)`, its low `x` corner
is `(vx, 0)`, whose image is `p + vx·a = V`: `XLo, YLo`. Otherwise `vx = 1`,
the kept span is `(x.0, vx)`, the corner is `XHi, YLo`. The frame's `b` is
`toward_face(a, orientation)`, so the face side is `y ≥ 0` under either
loop sense, and `sign_on` reads a `Point` by `ψ` at `p.corner(s, t)` and the
rates across both sides over the rectangle, which do not depend on the
frame's handedness. The guard's sign (`+1` where the line leaves `V`, `−1`
where it arrives) is `E`'s own way from `V` in both.

Demonstrated, and the finding (M3): mutant H keeps the wrong half where the
line arrives at `V`. **No `topo` row goes red** (689 of 690; only my row
does). The sweep body row does catch it (run 50493960238), so the arm is
pinned only by a 13 s slow-set row. Mutant G (the guard's sign wrong for
that orientation alone) and mutant I (`XHi` named `XLo`) are each caught by
existing `presentation_rows`.

### 3. The never-parted rows are the right negatives: HOLDS (confidence: high coplanar, medium non-coplanar)

`wedges_apart` only chooses a normal; `sign_on` then reads each presented
rectangle against the plane (`sign_on`, `injective.rs:18905`: the corner's value zero
within ε, and the rate across both sides one strict sign over the whole
rectangle). So a wrong parting needs a face point outside its presented
region, which is Claim 1 for the horn; the partner's presentation is
untouched. Gordan's strictness also refuses any partner piece that shares a
ray with the horn's quadrant, which covers a tilted partner whose plane holds
`E`'s ray.

Demonstrated: `r2_probe_no_sector_over_the_horn_is_parted` (`-r2-fuzz`)
asks `horn_against_sector` for 72 starts at 5° steps by six widths (4° to
170°). 233 of 432 parted; **none of them holds a direction of the horn's face
in its cell** (0° to 2.86°); and every sector off the closed quadrant
`[0°, 90°]` is parted, so the rows' positives are not accidents of four
chosen sectors. Mutant F (the wrong half kept) reds this row. A sector inside
the quadrant but off the horn (say 10° to 60°) is not parted: conservative,
and a real remainder nobody has filed (N6). I did not build a non-coplanar
partner; that half is by inspection.

### 4. No verdict moves outside the witness family: HOLDS on the fast set (confidence: high there; the slow set is unmeasured)

- Census (run 50496662544): with a panic where the cut is made, 3 of the
  8,365 fast-set rows of `topo` and `sweep` go red at the default ε, and all
  three are this PR's (`a_corner_at_a_vertex_alone_is_cut_…`,
  `a_horn_and_a_coplanar_sector_…`, `a_horn_off_a_shared_line_…`). **No row
  that existed before reaches the cut**, so none can have moved.
- ε 1e-6: 8,365 of 8,365. ε 1e-12: one red,
  `the_football_revolves::a_thin_lemons_lune_and_half_take_no_row`, a
  revolve's edge certificate; it is red on main `abb3fa742a` alone too (run
  50495789746). Not this PR's.
- Default ε: the head's own CI is green (`test (kernel)`, and the slow set
  the diff touches).

Not measured: the slow set at any ε but the body row, and editor-core.

### 5. Coupling with PR 9516 and PR 9520: HOLDS (confidence: high for 9516, medium for 9520)

- **9516.** The merge conflicts in text, in the test module only (both add
  rows at one place in `lens_reading_rows`); kept both. `topo`'s 722
  `injective::` rows of the two, `rest_nested_strut::` and
  `verbs_germarms` pass on the merge (724 of 724).
- The brief's worry, a horn read alone at `V` reaching `wedges_apart` from
  `horn_graph`, cannot happen: `horn_graph` is reached with the *curve*
  read, and at a vertex shared alone `corner_of` reads the line where one of
  the two is a line (`corner_of`, `injective.rs:12108`), so a line and arc corner alone
  goes to `present_plane_corner`. The two units present disjoint corners.
- 9516's filed P0 row
  (`two-plane-horns-meeting-tip-to-tip-at-a-vertex-shared-alone-are-not-parted`)
  traces one horn as `Through(YLo, [its line], 14v1)`. With 9515 in, that
  horn should be cut to `Point`. The pair stays unparted either way: the two
  quadrants share the ray across the common line, and Gordan refuses a
  shared ray. So 9515 neither closes that row nor makes it unsound, but its
  trace goes stale on merge (N5). By inspection.
- **9520.** Merges clean in text; I did not build it. A closed `O` cannot
  pass guard (1): its return to `V` is a piece in `R` after the run has left
  (`Unread`), or a piece falling in `x`. Unverified beside that: 9516's
  `horn_graph` calls `LensVertex::tied` with the signature 9520 changes, so
  those two may not compile together. Not this unit's.

### 6. The filed follow-ups are honest: PARTLY (liveness, yes; the first row's account, no)

Both are refusals, so both are liveness gaps and neither is a soundness gap.
But see M1 and M2: the first is the unit's own shape in its plainest pose,
and its row misdescribes it.

## Findings

### MINOR

**M1. The body row neither compiles nor passes on the gate. DEMONSTRATED.**
On `embedgate/main-into-gate-1217` merged with `c0e6f717e0`:
`rest_nested_strut.rs:265` builds `Budgets { max_cell_depth, max_cell_pairs }`
and the gate's `Budgets` has a third field, `max_decisions` (run
50490390665, `E0063`). With the field added (run 50493031028), the witness
passes and the body row is red: at `Interval`, as built and a hundred out,
the gate itself refuses the union
(`Err(ResultInvalid { NotFinished { EmbeddingUncertified { Uncertified { a: 9v3, b: 11v5, shared: Vertex(18v1), arm: Departure } } } })`),
which `Pinned::of` reads as nothing. The other eight cells are `Embedded`
there. The unit's row calls the witness a gate-landing blocker; the row this
PR adds will break the gate's merge of main twice over. The PR's own gate
probe predates the body row.

**M2. The remainder is the unit's own shape as built, and its row's
diagnosis is not what the trace shows. DEMONSTRATED.**
`a-horns-line-read-from-both-ends-keeps-its-reach-past-a-vertex-alone` (P2)
says the line's far end "rounds into the cell's reach". Trace (run
50490840533): at `Interval` as built, the horn `11v5` is read at the joint
136 times and every time in one cell,
`u (−1.0000000000000013, −0.9707…) × v (1.3999…, 1.4707…)`,
`x = (−2.5e−14, 1.0000000000001075)`. That is the face's **root cell**: it
holds the line whole, and the far end is its corner, not a rounding. The
walk halves only the partner `9v3`, to the depth floor. In the turned pose
the same root cell reads the same way, the horn's cell is then halved once
(`v` to 1.4353…, `x = (−2.9e−13, 0.5000000000004)`), `second` is `None`, the
cut is made, and the body is embedded. So there are two remainders in that
row: guard (3) at a cell holding the line whole, which the row names, and
the walk never halving the horn's cell in the as-built pose, which it does
not. On the gate this is a valid union refused (M1's run). The row also
cites an argument "in PR 9515's thread"; the PR has no comments and no
reviews, so the argument that the proposed `wall_past` test "should never
refuse a valid face" is recorded nowhere but that sentence. P2 for the
as-built pose of a P1 gate-landing shape looks low to me.

**M3. The cut's arm for a line that arrives at `V` is pinned by no `topo`
row. DEMONSTRATED** (mutant H, above). Every fixture the PR adds has the line
leaving `V`. The arm is half the cut and is exercised in the witness itself
(the trace shows `vx 1` cells at `18v1`/`17v1`), yet only the slow sweep row
would notice it kept the wrong half.

### NOTE

**N1. The PR body says "no new ε concession"; there is one, of the same
size, in a new direction. DEMONSTRATED** (the `1e-10` excess, Claim 1). The
start's concession used to cost nothing along the line because the reach
ran through `V`. I think it is acceptable; it should be said at the claim
site rather than denied.

**N2. The doc's connectivity sentence is wrong where `R` has no part below
the line. BY-INSPECTION** (Claim 1). `injective.rs:14031-14033` and the
inline comment at `14230-14235`.

**N3. The PR body describes guard (1) as "signed away from `E`".
BY-INSPECTION.** The code signs it along `E`'s own way from `V`
(`+1` where `vertex_first`), which is what the argument needs; the code's
doc is right and the PR body's phrase is backwards.

**N4. The `f64` cells and the witness are decided in the horn's root cell,
where the far end, `O`'s far end and the face's third edge lie on the
cell's own boundary. BY-INSPECTION, from the trace and the PR's own trace**
(`x = (−3e−15, 1.0000000000000038)`). `f64` judges them out of reach and
`Interval` in reach, which is the whole difference between the two scalars'
cells. Sound, since the region is then the face's whole box, but the `f64`
passes rest on an exact touch, and another size or pose may flip to
refusing. Not introduced by this PR.

**N5. PR 9516's P0 row's trace goes stale when both merge. BY-INSPECTION**
(Claim 5).

**N6. A sector inside the horn's quadrant and off the horn is never parted,
and nothing files it. DEMONSTRATED** (the grid: nothing between 0° and 90°
parts). The quadrant is a quarter plane standing in for a face of zero
angular width at `V`.

**N7. The cut is not a horn's alone. DEMONSTRATED** (the fuzz cuts at every
heading under a right angle). Every line and curve corner leaving forward at
a vertex alone, in a cell reaching past `V`, moves from the named line's
plane to the wedges' or the headings' plane. The census says no fast-set row
is such a corner today, so nothing pins that the new plane is as live as the
old one for them. The PR body and the doc both present the horn as "the case
that needs it", which is true and narrower than what changed.

## Style

Questions exercised: Q1 (prose sweep and a data sweep over the diff and the
touched files), Q2, Q3 (by mutants), Q4, Q5, Q6, Q7. Q8 in part:
`rest_nested_strut.rs` read whole; `injective.rs` is 67,515 lines and I read
only the functions on the cut's path (`present_plane_corner`, `corner_reach`,
`leaves_line`, `walk_from_vertex`, `corner_of`, `present_corner`,
`planes_through`, `wedges_apart`, `sign_on`, `tied_side`, `through_read`,
`past_read`), not the file.

- **S1 (Q1, sure).** `crates/sweep/tests/rest_nested_strut.rs:173-222`: a
  third hand copy of "the program's five poses". The turn about
  `(2, 3, 6)/7` appears in six sweep test files, and `Pose::Mirrored` is
  `self_intersection_proves_injectivity.rs:3981`'s
  `mirrored_across_a_generic_plane` again, point and normal included.
  `topo::test_support_meeting` has a `Pose` and `poses()` with a different
  ladder. A class: I would look at every file that spells
  `2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0`.
- **S2 (Q1, sure).** `rest_nested_strut.rs:23`: the `Scalar` trait alias
  is the thirteenth `trait Scalar` under `crates/*/tests`.
- **S3 (Q1, sure).** `injective.rs:64957-64974`, `plane_corner_alone`, is
  `plane_corner` (`64572`) with `OnShared::Alone` and another return. Two
  helpers for one call.
- **S4 (Q1, sure).** `injective.rs:65052`: the wall row rebuilds
  `horn_piece`'s vertices by hand, the literal
  `(0.5 * 1.0_f64.sin(), 0.5 * (1.0 - 1.0_f64.cos()))` again, under a
  comment that says so ("[`horn_piece`]'s vertices"). PR 9516 copies the
  same literal a third time.
- **S5 (Q1/Q2, sure).** `injective.rs:14026-14038` and `14230-14235` state
  the cut's argument twice, the function's doc and the comment at the site,
  in different words, and both carry N2's flaw. The guard's `leaves_line`
  call (`14243-14254`) is the call sixty lines above it with two arguments
  changed.
- **S6 (Q2, likely).** The justification is about three times the length
  of the code it defends, and the part that needed care (the conceded start
  along the new axis) gets seven words.
- **S7 (Q3, sure).** M3 above: the orientation arm.
- **S8 (Q3, likely).** `rest_nested_strut.rs:282-316`, `Pinned::AtVertex`
  and `Pinned::AcrossEdge` pin a refusal at *some* vertex or edge, of any
  two faces. A different pair refusing at a different vertex passes the row.
  The measured cells name `9v3`/`11v5` at `18v1`.
- **S9 (Q3, likely).** The six sectors in
  `a_horn_and_a_coplanar_sector_at_a_vertex_alone_are_parted` are all at
  least 5° off the quadrant's sides; nothing sits at the boundary (a sector
  ending at 90°, or starting just under 0°). My grid found nothing wrong
  there, so this is coverage, not a defect.
- **S10 (Q4, likely).** `wedges_apart`'s doc (`injective.rs:21497-21503`)
  lists who mints a `Zero::Point` it reads: a chart's corner of two clips,
  a rectangle's corner, a piece of a two-line corner, "a pointed cone under
  a half turn". A line corner's quadrant at a vertex alone is now a common
  minter and is not in the list; `planes_through`'s doc above `21611` is
  in the same state. Code right, sentence rotted.
- **S11 (Q5, sure).** `rest_nested_strut.rs:1-8`: the file's header is the
  REST union on a pinch apex. It now holds an EMBEDCORNER door row on a
  block with no notch, 190 of its 361 lines, and the header says nothing of
  it. The territory check itself reports the file as another program's.
- **S12 (Q5/Q6, likely).** `.config/nextest.toml:1334-1335`: "each union
  asked whole at the gate". The row asks `topo::clearance::embedded`, the
  door, on main; on the gate it does something else (M1). And the
  `6.82 s` is one hosted reading: mine were 12.7 s, 13.1 s and 14.8 s for
  the same row.
- **S13 (Q6, likely).** `rest_nested_strut.rs:344`,
  `let fine = tol().eps() < 1e-9;`: the boundary between the two pin sets
  is a number nobody measured. The cells were taken at the default,
  1e-6 and 1e-12; the probe's own 1e-9 option falls on the unmeasured side
  of a strict inequality.
- **S14 (Q6, likely).** The mirrored `Interval` cell at ε 1e-12 is pinned
  `Escalated` and, unlike its two neighbours, cites no filed row. Disclosed
  and unscheduled, unless an existing row covers that containment predicate;
  I did not find the citation.
- **S15 (Q6, sure).** M2's citation: a filed row resting on an argument "in
  PR 9515's thread" that is not there.
- **S16 (Q7, unsure).** Guard (3) and guard (2) are stated as "nothing else
  is in reach", but what they test is two different things: a `Vec` being
  empty and an `Option` being `None`, both computed by `corner_reach` for
  another purpose. A two-edge face shows the gap between the name and the
  test (the far end is in `R` and `second` is `None`). It is sound there;
  I would still rather the cut asked the question it argues from.
- **S17 (Q7, unsure).** The fix cuts the rectangle to a quarter plane for a
  face that is a cusp. It works for the witness because the sector lies in
  another quadrant. N6 and the tip-to-tip row are the same limit seen twice;
  this reading will not be the last word on a horn at a vertex alone.
- **S18 (structural-fix trap, likely).** The brief asked for no second
  spelling of one logic. The PR adds no separator, which honours that, but
  it does add a second place that decides "the face lies in the quadrant at
  `V`": `present_vertex_corner`'s quadrant (`after_quadrant`) refuses the
  horn `Local`, and `present_plane_corner` now presents the quadrant for it
  by another argument. Two quadrant readings at a vertex alone, with
  different guards.

## Corrections to the dispatch

- The brief's Claim 5 hypothesis (a horn read alone reaching `wedges_apart`
  from `horn_graph`) describes a path the tree does not have; see Claim 5.
- "Mutant A reddens `every_sampled_face_point_lies_in_its_quadrant`":
  confirmed, with four others.
- The brief calls guard (3) "no far corner in reach". What the code tests is
  `second.is_none()`, which is also true with the far end in reach on a
  two-edge face (Claim 1). Sound, but not the same statement.
- The PR's mutant table (A to D) reproduces exactly on the head.

## Time

Waiting on the build slot: about 4 minutes (the first build). Building
locally: about 14 minutes (one seeded build of `topo`'s lib tests at 4
minutes, ten incremental ones at about a minute). Running locally: about 18
minutes. Waiting on hosted CI: about 85 minutes of wall clock, most of it
beside the local work; the last 15 waiting on the fast census alone.
