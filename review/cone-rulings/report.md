# Review: a cone's rulings measured beside the region (PR 12442)

Two readings. The first is of head `233cb10e0152`, which its author withdrew
while it was being read; the second is of `3f2d61cf2415`, frozen after the fix
pass, and **its verdict is the one that counts**.

**VERDICT, `3f2d61cf2415`: APPROVE-WITH-FIXES.** No count is wrong in any
draw past what the band leaves open, and every defect of the first reading is cured at its cause. One new
finding is worth a fix: the choice of start does not see how far the start is
from the region (N1).

"Right" below is the count and the pieces of a counter that reads no kernel
code: the exact trigonometric polynomials of the pair, in 70 digits. ε is the
run's linear tolerance.

# Second reading, `3f2d61cf2415`

## The findings of the first reading, one by one

| # | finding on `233cb10e0152` | state |
|---|---|---|
| F1 | MAJOR. Two cones with their tips close together ran out of cells | **cured at the cause** |
| F2 | MINOR. `E`'s rounding over `16\|u\|` with the tips close | **cured** (derived, and drawn) |
| F3 | MAJOR. The reach was asked at the region's centre, which for a whole section is the apex | **cured at the cause** |
| F4 | MAJOR. Poses newly refused for another cause than the far apex, which the body denied | **cured** |
| F5 | MINOR. Seconds where main takes milliseconds, with a region centred far off the section | **cured** |
| F6 | NOTE. `against_cone` decided the second apex twice and dropped the second answer | **cured** |
| F7 | Mutants that no row caught | **mostly cured**; two of this reading survive (N4) |

- **F1.** Tips 1 m to 0.02 m apart, region 2 m: right at all seven (the old head
  refused). The nine cells of 40 poses, region 0.3, 0.6 and 2 m, tips 0.6, 0.2
  and 0.06 m apart seen from 2 m: 40 of 40 in each, none wrong, where the old
  head fell to 0 of 40 and main gives 39 or 40.
- **F2.** With the apex as the start, `L` falls with the tips' distance, so the
  rounding of `E` over the clearance's length falls with it. 450 poses of two
  apexes in or beside the region are answered as the exact count has them, but
  one at ε = 2e-12, refused on main and here.
- **F3.** The pose 760,000 km off that listed 8 loops where there are none is
  refused. 60 poses a cell with the ball about the apex: at 0.1, 0.5 and 0.75 of
  the reach all right, at 2 and 10 times it all refused, at ε = 1e-9 and 1.37e-12
  alike; 40 a cell drawn within 300 ε of touching, likewise. Points listed stand
  up to 1.7 ε off a surface at 0.75 of the reach.
- **F4.** Of 4,100 poses in ten families at 1e-9 and 2e-12 none that main answers
  is refused, but 19 slender ones at 2e-12, all `ApexPastReach`. The 78.8° cone
  against an oval is answered, as on main.
- **F5.** A region centred 0 to 100 m off the section: 10 ms or less against a
  wall, an oval wall and a cone, and right.
- **F6.** The divided sweep's cone is now built at the apex in that arm, with
  nothing decided again.

## New

**N1. MINOR. The start is chosen by a length that leaves out the distance to the
region, so listed points stand hundreds of ε off a surface where the circle
gives hundredths.** `crates/geom-brep/src/pair_section/cones.rs`
`Carrier::ruled_beside`, `APEX_LEAN`; `ruling.rs` `RuledCone::size`.
DEMONSTRATED. `size` is `|C − P| + |ρ| + |ρ₂|`, and a meeting is `B + t·v`, with
`|t|` the distance from the start to the region. Two slender cones with their
tips a few metres apart and hundreds of metres away have an `L` of the same few
metres at the apex and at the circle, the lean takes the apex, and the root then
rounds over a length of hundreds of metres, divided by a small `p₂`. In one pose
of an ordinary draw `L` is 3.2 m at the apex and 1.2 m at the circle, and the
apex is 184 m from the region.

Cones 0.3 to 1 m wide at the region, tips up to 3 m apart, ε = 1.37e-12, all
inside the reach (3.5 km), 60 poses a row (20 in the last). "Always the circle"
is the same tree with the choice set to the circle.

| tips off | worst point here | poses with a point past ε | worst, always the circle | answered: here / circle / main |
|---|---|---|---|---|
| 30 m | 0.40 ε | 0 | 0.004 ε | 60 / 60 / 28 |
| 100 m | 4.7 ε | 24 | 0.004 ε | 60 / 60 / 26 |
| 200 m | 20 ε | 39 | 0.011 ε | 60 / 59 / 12 |
| 400 m | 111 ε | 36 | 0.019 ε | 59 / 54 / 7 |
| 800 m | 438 ε | 36 | 0.036 ε | 59 / 51 / 4 |
| 2,000 m | 1,390 ε | 13 of 19 | 0.075 ε | 19 / 16 / 1 |

It scales with the scene: at 1e-9, a pair a hundred times as large is off by
64 ε, and one ten times as large by 4.3 ε. At 1e-9 and the size of the table it
is under ε to 1 km.
- **The doc is false there**: `APEX_LEAN` says that "the reading from the apex
  rounds as that many times the circle's does at most". It is some ten thousand
  times. `size`'s "the length every reading here is formed of" and
  `RuledCone`'s "no length read here is a slender cone's whole" go with it.
- **What limits it**: every count was right. At such a distance a cell at the
  sweep's floor is some thousands of ε wide, so a near-touch refuses before the
  error can turn it. 120 poses with the ball put 15 to 400 ε either side of a
  piece's first touch gave no wrong count. And the march mends the points: of 63
  such sections that I had it carry, none is past 0.3 ε at nine places along each
  piece. So no wrong body follows that I
  found. I did not trace every reader of a listed witness or cut end.
- The apex start also answers more here (59 against 51 at 800 m), so the circle
  alone is not simply better. Confidence: sure of the fact and the cause, likely
  of the grade.

**N2. NOTE. The divided sweep trusts its start, and nothing holds it to that.**
`ruling.rs` `DividedCone`, `sweep_divided`. It reads `t = −p₁/p₂`, which is a
meeting only where the start is the apex; handed a circle, it reads meetings that
are none and can list nothing with no refusal, which is the silent loss that the
body tells of. Its one caller is right: both places that decide the apex `Zero`
build the cone at the apex (`Carrier::against`, and the arm of `against_cone`
that now spells the same construction again). The precondition is in neither the
type nor an assertion, nor in the docs of either. Likely.

**N3. NOTE. One pair is answered in one order and refused in the other**, on main
too. With the second cone's apex 10 ε to 1e5 ε off the first, the ruling that
passes it has an `E` of the gap's square, which stands in band. Of 109 such
refusals at 1e-9 main refuses all, and 36 are answered with the operands
exchanged. The new row's doc says it; no tracker row does that I found. Sure.

**N4. NOTE. Two mutants of mine survive** the six new or changed rows (run
alone): a cut placed half of the way from the band's edge to the cell's end
(`band_edge`), and a part skipped where its discriminant is not wholly positive
(`sides_over`, `hi` made `lo`). The first changes no answer in 500 poses. The
second drops the part that holds the branch point itself, so it is unsound, but
it gave no wrong count in 9,600 poses drawn with the ball's surface 3e-8 to
1e-2 m from a branch point, and 18 answers, all right, that the tree refuses. So
the rows do not pin which parts may be skipped. Sure that they survive, unsure
that the second can lose a piece.

## What was asked

**`band_edge` ends, and leaves nothing unread** (derived; executed). The cut is
`edge + (end − edge)/64` with `edge` between the decided end and the middle and
more than 1/64 of the cell from that end, so either piece is at most 0.985 of the
cell, and the cells read are capped (`CELLS`). That alone bounds
the depth by some 1,800, and where the reading crosses its band once an end is
cut off in a step or two. 1,600 poses at ε = 1e-6 ran on a 256 KB stack. The two pieces share
the cut, the last in-band stretch is a cell of its own, and `in_band_stretch`
hands the positive strip to the arc and drops only the strip on the negative
side of a monotone `Δ`. No gap.

**The skipped parts hold no meeting at any member** (read; executed). A part is
skipped on the upper end of `Δ` over it, and over a box `select_le_zero` keeps
both where members differ, so a part is left out only where every member's
rulings miss. The arc's own end part is always read. At half-widths 0 and 1e-12
on every stored number, 60 poses in each of six families answered as at `f64`,
but two beside an apex a few bands off, which the box refuses.

**`|E|/20L` stands, and so does `|E|/16|u|`.** The argument now in
`RuledCone::clearance_length` holds at each step, `p₂ = 0` and a small `L`
included: both sides scale alike, so `L` small is no special case. The least
ratio of the true clearance to the floor over 344,000 fresh pairs (flat, slender,
one slope, near-parallel, along an asymptote, either apex beside the circle) is
5.00 for the first and 4.00 for the second, as in the first reading.

**Another way to an empty list with no refusal: none found.** By reading, a list
is empty where every cell of `Δ` is decided negative, where a loop's every leaf
is decided outside, or past N2's precondition. By running, one list was empty
where the exact section has a piece: at ε = 1e-6, a piece that reaches into the
region by less than 10 ε, which is the band's to give either way. 500 poses with
the apex decided on a wall, a ball or a cone are answered on both trees with the
same tallies of pieces, and where no piece is listed the touch at the apex is.

**The closed SECTCONE row is closed.** I drew 1,800 apexes 10 ε and more off a
wall, an oval wall, a ball or a cone, half of them within 15 ε, at the three ε:
every answer is right. Of 400 more at 1e-9 whose refusals I traced, 144 of 145
beside a wall and 60 of 61 beside a ball are answered. The two refused stand 10.2
and 13.3 ε off and are refused on main. Beside a cone the refusals are N3's. The
row in `topo` was read and not run.

**Nobody pairs two lists.** The premise does not arise today. `section_table`
holds one section for a pair of surfaces, and a cone pair is read over the
operation's region (`reads_its_own_region` leaves it out), so two faces of one
cone are read from one start with one list. `join::partners` compares a germ's
branch only within one pair of faces. `replace_face`, `offset_derive` and import
each pick from their own list by geometry (read). Executed: 21 drafted bosses, of
0.1° to 30°, less a leaning hole, 16 of them with a narrow groove round them and three with
an extra corner on the wall, so that two faces of one cone stand side by side, a
short one and a long one: 20 build, each
within 8e-7 m³ of an integral that reads no kernel code. One is refused, at 0.1°
with a groove, on another reading (an edge leaving a curved face), on main too.
**This holds until the cone pairs are read over their own region**
(`work/sectcone/the-cone-pairs-decide-their-apex-where-no-face-holds-it.md`), and
it is that unit's to ask again.

**The 2,104 past the reach.** 800 poses of my own in a 600 m region at 1.37e-12,
each apex's distance formed in 50 digits: of 635 that main answers 176 are
refused, all `ApexPastReach` and all past 3,470.6 m (the least at 1.005 of it),
and none that stands within is refused. Against a ball the place asked is the far
side of a ball of twice its radius.

**The mutants.** Red, on the rows that the body names: no cut at the edge, the
missing rulings read, the arc read from its wrong end, only one of a cell's ends
tried, always the circle, always the apex. The division never: red too. The second floor
made 20 times too large passes these six rows; its own row, in the library, caught
the like on the first head and was not run again.

## The claims on this head

| claim | result |
|---|---|
| C1 second floor, C2 first floor | stand (derived and executed) |
| C3 a ruling read from the circle | stands for the count; its rounding is N1's |
| C4 every piece and no other | stands (executed: some 6,000 judged answers, none wrong) |
| C5 what still refuses is a near-touch, nothing new but the far apex | stands (executed) |
| C6 past the reach it refuses, and nothing else meets it | stands (executed) |
| C7 the apex's division | stands (executed), with N2 |
| C8 over a box | stands (executed on 720 poses) |
| C9 no charge owed | **falsified at a slender pair with close tips** (N1) |
| C10 the rows can go red | stands, but for N4 |

**Spec deviations.** The SECTCONE row is closed by the sweep's cuts and not by
what it said would close it: reported, in the row and the body. N1's loss of
digits is SILENT: the body gives the farthest point by place, and the 600 m place
shows it at 6e-9 m against main's 6e-10 with no word of why.

## Style

Exercised: the docs against the code, second copies, names, test honesty, shape.
None blocks. The first two matter most.

- **S1.** `cones.rs:397`, `ruling.rs:1422`. The docs of the lean and of `size`
  promise a bound that leaves out the distance along the ruling (N1). Whoever
  trusts them will put another reading on the same start. Sure.
- **S2.** `ruling.rs:38`. The module docs still say that a branch cell is halved
  toward its branch point and escalates at the floor. It is now cut at its band's
  edge, shrunk to the in-band stretch and read in 64 parts. The one page that
  tells how the sweep works does not tell of the change. Sure.
- **S3.** `ruling.rs:3161` and `:3292`. `branch_side` and `passes` meet the same
  trouble in two ways, one with a flag `shrunk` and a helper for the stretch, the
  other with a counter `parts` and no shrinking. They were near twins before, and
  have moved apart. Likely.
- **S4.** `cones.rs:994` and `:518`. The cone ruled from its own apex is built in
  two places with one precondition (N2). A constructor with that name would say
  it once. Likely.
- **S5.** `cones.rs:434`. `within_reach` makes a point on the axis at a chosen
  distance so that `apex_within_reach` can measure that distance back. The
  question is about a length, and the point is nobody's place. Likely.
- **S6.** `ruling.rs:565` and `:637`. `Cell::middle` is a field holding a cosine
  and a sine, and a method giving a cell. Likely.
- **S7.** `ruling.rs:3245`. `sides_over` reads the arc's own part first and then
  again in the fold, and falls back to the whole cell for parts that cannot be
  empty. Unsure.

**The class** is docs that state more than the code holds (S1, S2), with a second
copy left by a fix (S3, S4).

**Rubric.** Idiom and structure 4 (one rule of start for the three partners; the
twins of S3). Test quality 4 (every named mutant goes red; poses with exact
counts; N4). Doc and comment honesty 3 (S1, S2; the body is candid on what it
loses but for N1).

## Executed, and only read

Executed, in an optimised local build at the head, beside main `7c20fec5a28a`:
4,100 poses in ten families against main and the exact count, one further family (the partner's apex on the cone) stopped at its time limit with
nothing printed; 2,200 poses of apexes a few bands off, 1,800 with the ball beside
a branch point, and 9,600 more of those under a mutant; 500 with the apex on its
partner; the slender pairs of N1 at three scales, 640 poses, and 120 near a touch; 720 boxes; 800 in the 600 m region; the floors;
ten mutants on six rows; 21 bodies here and 4 on main (five more that I drew had a
cutter whose own outline crossed itself, and tell nothing). Only read: the readers
of the lists in `topo` and import, the new row in `topo`, `docs` and `work/`. Not
run, being the author's: the slow sets.

**Rows worth keeping as code:** two slender cones with tips 3 m apart and 400 m
off, every listed point within ε of both surfaces; and a grooved boss of 1°, half
height 1.2, less a tapered hole leaning 60° and 0.2 off, with the groove at 0.82
and 0.02 wide, held to its volume.

# First reading, `233cb10e0152`

**Verdict: NOT-MERGEABLE-AS-IS.** It was cut short when the head was withdrawn,
so the integration rows, the boxes and the bodies were not run on it.

- **F1. MAJOR**, `cones.rs` `Carrier::circle_beside`. Two cones of 30° and 25°,
  tips 0.2 m apart, in a 2 m region centred at (0, 0, 1.5): main lists the three
  pieces and the head refused, its cells spent. Of 40 poses with a region of
  0.3 m seen from 2 m, tips 0.06 m apart, main answers 40 and the head none. With
  the apex as the start where the tips are near, all nine cells gave 40 of 40.
  DEMONSTRATED, sure.
- **F2. MINOR**, `RuledCone::clearance_length`. `E` rounds as `L²` and is divided
  by `16|u|`, so the margin is off by 1.1e-8 m at `L` = 10 m and tips 1e-6 m
  apart. No wrong count: the cells ran out first. Sure.
- **F3. MAJOR, remote**, `Carrier::within_reach`. Asked of `region.center()`,
  which `cones::whole_ball` puts at the apex, so it could not refuse. With the
  apex 760,000 km off, 8 loops were listed where the exact section has none; 3 of
  120 wrong at 300 times the reach, none at 100 times. DEMONSTRATED, sure.
- **F4. MAJOR**, the body's claim. Newly refused for other causes than the far
  apex: 38 of 144 poses with close tips that main answers, 6 of 49 pairs of flat
  cones, 1 of 289 with the apex in the region, and two single poses at 2e-12.
  DEMONSTRATED, sure.
- **F5. MINOR, cost.** A region centred 100 m off a 1 m section took 2.4 s against
  a wall and 5.2 s against an oval one, under 10 ms on main. Sure.
- **F6. NOTE**, `ConeRuledPose::against_cone`. The arm for the second apex decided
  it again and dropped the answer. No pose found. Likely.
- **F7.** Of ten mutants run on 32 library rows, four went red: the second floor
  dropped or made 4 or 1 times `L`, and the reach's refusal dropped.
- C1 and C2 stood, derived and over 1.05 million pairs. No count was wrong in
  3,600 poses over ordinary regions.
