# Review of PR 10788, each touching conic's own arc

Frozen head `2411e1ece5`, against its merge base `a3de362972`. Every
`file:line` is at the frozen head. The probes and the run-time mutants are on
this branch only. `e` is the band's escalation and `ε` its zero, so an end is
meant to stand `2e = 20ε` off.

## Verdict: NOT-MERGEABLE-AS-IS

1 MAJOR, 3 MINOR, 7 NOTE.

On every pair of ordinary shape that I drew, the change does what it says: no
end falls short, both orders agree, and nothing but the arcs moved. What
blocks is one regression. The search stops at places that it takes for "the
pair's other meetings" and that are not, and there an arc ends on the touch
itself. It needs an ellipse so thin that it is under about `ε` wide where it is
touched, so how much weight it deserves is the orchestrator's call. I rate it
MAJOR because it is a right answer on main that is now wrong, it happens on
nearly every such touch, and the code's stated premise is false.

## MAJOR

### M1. A candidate that is no other meeting stops the search, and the arc ends on the touch. DEMONSTRATED, a regression

`crates/geom-brep/src/curve_pair/pose.rs:3638-3643` builds `others` from
`found.roots` and `found.touches`; `parted.rs:54-62` stops the search at them;
`parted.rs:12` gives the premise: "The pose found every meeting of the two
conics, and the search stops short of the next one."

`others` holds the subdivision's **candidates** and not meetings. Two kinds of
candidate are no other meeting:

- **The same meeting found twice.** Where an ellipse is under about `ε` wide,
  the other curve touches both its sides to within the zero. The pose places
  two touches and `meet` answers one meeting. On the other curve the twin's
  foot is the touch's own, or a hair beside it. The run to it is `0`, or `1e-9`
  radians, or a hair under a turn.
- **A phantom.** Near a thin tip the residual is a loose lower bound, so a
  place truly `6.8ε` off can read zero (`f4#1172`, by my reading of its
  geometry). It is listed as a candidate, and `meet` drops it later.

The reader gets one meeting, no hint of a second, and an arc of no length on
one side or on both. That breaks `Parting::ends`' own contract
(`kind.rs:100-106`): the ends lie either side of the touch.

**Input** (`review/bench/needle.rs`, ε 1e-9): a circle that touches an ellipse
from outside, on the ellipse's long side near its tip. One case: the ellipse is
`1.4092e8ε × 22.83ε` (14 cm by 23 nm), the circle has radius `5484ε`, and the
touch is at the ellipse's angle `-0.01122`. The circle's arc is `-2.9e-5` to
`+0.115` rad, so its short end stands `2.3e-6 ε` off, not `20ε`.

| ellipse's width at the touch | touches with an end under `ε` off, here | main |
|---|---|---|
| all of the first run (angles 0.001 to 0.05) | 1,185 of 1,185 | 0 of 1,185 |
| `ε/8` to `ε` | 924 | 0 |
| `ε` to `2ε` | 2 | 0 |
| over `2ε` | 0 | 0 |

The second to fourth rows are of a run of 1,390 touches over angles to 0.3.
In the general sweep, 56 ends of 9,440 on thin ellipses were short this way,
and two arcs had no length on either side
(`f4#517`: `19310ε × 188.3ε` and `5.37e9ε × 27.52ε`, ε 1.37e-12).

**It reaches the census.** `b5_census_sweep` asks `face_interiors_meet` about
two pieces that kiss from outside and share nothing, the middle of one arc
within `ε` of the other. At ε 1e-9, over 8,000 draws with a thin ellipse, five
pairs now answer `Ok(true)` in both orders where main did not:

| ellipse | circle's radius | main | here |
|---|---|---|---|
| `9.3786e6ε × 27.722ε` at `-0.014256` | `1984.6ε`, middle `-25.96ε` off | `Ok(false)`, right | **`Ok(true)`** |
| two others | | `Undecided` | **`Ok(true)`** |
| two others | | `Unbuilt` | **`Ok(true)`** |

At ε 1e-6 the same draws gave none. It is loud: a right body is refused. Main
is itself wrong on 115 of the 19,573 pairs that built, and this branch on 113.
So the total does not worsen, but these five are new.

The twin also makes the arc depend on the order: `f4#676` has the circle's far
end on the touch in one order and `0.0043` rad off in the other.

No fuzz draw reaches this. `parted_fuzz`'s `draw` never makes an ellipse
thinner than a hundredth of its length, but for the clamp to the band.

## MINOR

### m1. An end can stand hundreds of times `2e` off, and tens of times too far along. DEMONSTRATED

`parted.rs:83-90`. The distance read is a lower bound, and off a thin tip both
of its limbs are loose: about `b·√(2d/a)` at a distance `d` from the tip of an
`a × b` ellipse, once `d` is well past `b²/a`. So the search runs on well after
the curve has parted.

| pair, in ε | true distance of the end |
|---|---|
| `1.956e6 × 1.116e4` and `1.429e5 × 83.36` | 398 times `2e` |
| `1.805e7` circle and `1807 × 24.07` | 48 times |
| `381.9 × 33.36` and `543.9 × 61.06` | 3.1 times |

Of 28,288 ends in the family of ordinary sizes, 1,072 stand more than 5% too
far off, and the longest run is 14.6 times the first true place. I found no
wrong answer from this: a reader asks only about points on both edges, and the
search is bounded by the next meeting. But `Parting::ends` now promises "as far
as it does" with no hint that a long arc is normal, and the body's "stands `2e`
off" is not what happens. The body's table counts ends that are too short and
none that are too far.

### m2. No row holds that the search before the touch stops at the next meeting. DEMONSTRATED

`parted.rs:62`. With `free(...)` dropped from `behind` alone, all 128 rows of
`parted_fuzz`, `kind_rows`, `meet_rows`, `in_one_plane_rows` and
`touch_spread_rows` pass, and so does the fuzzer at 20 times its effort. The
same mutant puts 71 ends past another meeting in my sweep (`f0#108`:
`360.7ε × 147ε` and `1088ε × 20.84ε`, the arc `5.75` rad long where a meeting
lies `0.77` along). `an_arc_stops_short_of_the_next_meeting` tests the side
after only. The body says "the other meetings ignored" is red; that holds only
for both sides at once.

### m3. No row holds that an arc is no longer than it need be, beside an ellipse. DEMONSTRATED

`parted_fuzz.rs:255`, `:370`. `wrong` fails an end that is short and never one
that is far. The one fixture that bounds the length is against a circle, where
the bound is the distance. These mutants pass every row, and the fuzzer at 20
times its effort:

- `beside` dropped, so that the bound is `s·|λ − 1|` alone, which is far looser
  off a tip;
- the search started at eight times `least`;
- the run grown fivefold a step and not twofold;
- where nothing is clear, the last place looked at and not the greatest.

## NOTE

- **n1. The guard of one turn is not needed on anything I could reach**
  (claim 6). With it removed, no arc ran past a turn in 78,800 pairs near one
  curve (five bands, `e/ε` 2.4 to 30) and 24,000 flat conics lying along a
  larger one. I have a reason for small conics and none for the rest. Where
  `least` is over a 32nd of a turn, which is a conic of semi-axis under about
  `10.2e`, both ways walk one grid of 32 places, so the two ends sum to a turn
  at most. A larger conic must stay within `2e` all round without being the
  same curve, and the pose refused every such pair I drew. Keep the guard, or
  say this beside it.
- **n2. The branch "as far as it gets" is nearly dead in the search**
  (`parted.rs:108`). Over the sweep, returning the last place in its stead
  changed 28 lines of 47,312, all but one on a thin ellipse. Two circles use
  the closed form, which is tested.
- **n3. "Less than a hundredth" (`parted.rs:98`) is stated and not derived**,
  and nothing on hand measures it, for the reason in n2.
- **n4. No number ends the search in silence** (`parted.rs:45`). A NaN length
  or bound skips the loop and the answer is a run of `0`: an arc of no length
  that looks like an answer. BY-INSPECTION; I did not reach it.
- **n5. Over a box the ends are not proved for every member.** The old
  bisection proved the residual past the level over the box; this one reads
  middles. I took members at the corners of boxes up to `0.45ε` wide. Where the
  touch was answered, the worst end stood at `0.966` of `2e`, well past `e`. So
  it held on what I ran, and no line of the code says why.
- **n6. A sibling row is stale.**
  `work/ovoid/a-touchs-crossing-or-side-is-re-decided-from-tangents-at-its-one-point.md:79-83`
  still says that the second's arc "can be too short", and cites the row that
  this PR closes.
- **n7. Two topo rows are red at ε 1e-6 on main too**, on the same seeds:
  `every_torus_touch_holds_against_a_sampling_oracle` and
  `a_boxs_crossing_answer_is_every_members`. Their fixtures are not decided at
  that ε. Not this PR's.

## The claims

1. **Each end stands `2e` off, or at the farthest: BROKEN**, by M1 (too short)
   and m1 (too far). Otherwise held.
   - *What it is.* The brief says `2ε`; the code and the page say twice the
     escalation, `2e`.
   - *Two circles.* A point of a circle `r` whose centre is `d` from the
     other's stands `ρ` from that centre, `ρ² = r² + d² + 2rd·cos φ`. The place
     `2e` off is `ρ = R ± 2e`, which is what `past` solves, with the roles
     swapped for the second. Where `R < 2e` and the first is inside, `rim` is
     negative and only its square enters. A false root would then need
     `|r − d| < 2e − R`, with `r + d = R` at the touch, so `d < e`, which the
     centres' decision rules out. Held.
   - *The search.* 47,312 arcs of 23,656 touches judged in 128-bit floats, by bisecting the
     foot's own equation. ε 1e-6, 1e-9 and 1.37e-12; sizes `1e-4` to `1e3` m and
     from the band up; positions to 1 km in tilted planes; both sides; at the
     apexes, near them and between. Away from thin ellipses, one end of 85,184
     fell short, at `0.967` of what its curve reaches.
   - *The first place.* A later one is returned at times (m1). I found no
     meeting jumped over but for M1's.
2. **It ends, and says so where it cannot: held for ending, not settled for
   saying so.** The steps are the doublings from `least`, at most about 32 more,
   and 60 halvings, with a stop where a step makes no progress. On n4 nothing
   says so. `Dual64` gave `f64`'s arcs exactly over 372 touches, and `Interval`
   and `Sym<Interval>` to `7e-6` of the arc over 370. Those two answered 10
   pairs otherwise than `f64`, a refusal or another count. I did not ask main
   the same. Boxes: n5.
3. **The order does not matter: held, but for M1.** On 22,002 pairs answered in
   both orders, away from thin ellipses, the ends measured from the touch agree
   to `1e-2` of the arc on all but three. I looked at one of the three, and at
   four on thin ellipses: the ends themselves agree, and only the reported touch
   moves, whose place is main's (claim 4).
4. **Every other answer is unchanged: held.** Kind, sides, normal, places with
   their margins, points, and each refusal's text are identical to main on
   62,910 reads at `f64` (31,455 pairs, both orders), 49,828 with a touch. I
   compared `f64` only.
5. **What reads the stretch still holds: BROKEN by M1**, held otherwise. The
   one reader outside `curve_pair` is `census::touch_holding`
   (`census.rs:16734`), through `inside_first_by`. Ring paths, the walk and
   `half_angle` read no ends. On 39,134 kissing pairs at ε 1e-9 and 1e-6, five
   answers got worse (M1), and 11 that were wrong on main are now right or
   `Undecided`.
   None of the 8,000 pairs of ordinary ellipses was wrong; 49 were refused, on main too.
6. **The guard:** n1. No pose found, and no full proof.
7. **The rows can go red: partly.** 17 mutants of mine, each switched at run
   time. Red: the target at half, 0.9, 1.05 and 1.5 times `2e`; four halvings;
   strides of a quarter of the run, and unbounded; the second circle always
   outside; the second circle's azimuth flipped. Green and equivalent, or near
   it: a finer stride; the bracket's other end; the guard. Green and a gap: m2
   and the four of m3.
8. **The costs: held in size.** Release build, one core, best of 15 runs of
   2,000, two goes. Mine are other poses than the body's.

   | pair | branch's first base | main | here |
   |---|---|---|---|
   | two circles, touching outside | 11.8 µs | 11.7 µs | 11.6 µs |
   | ellipse and circle | 41.6 µs | 39.9 µs | 49.0 µs |
   | two ellipses | 75.8 µs | 75.3 µs | 82.8 µs |
   | ellipse and circle, at `Interval` | 806 µs | 798 µs | 991 µs |

   So a quarter more at `Interval` for an ellipse and a circle, which the body
   does not give.

   **The aside is not reproduced.** At `26db685521`, the parent of the branch's
   first commit, two touching circles take what they take on main: 11.8 and
   11.7 µs. Without debug assertions both stand between 11 and 15 µs. I never
   saw 4.7 µs, so there is no commit to find. The author's build at the first
   base may have been made otherwise.

## Departures from the unit

- **Reported:** the row's fix was "the same subdivision with the roles swapped",
  and this is a new `f64` search. The body says so and gives the reason. The 11
  poses that now read `Undecided` are reported in the body and the row.
- **Not reported:** the ends of the *first* conic moved too, from a proved
  bisection on the convex piece to the search (n5). The body says each is
  searched along, and not that a proof over a box went.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. Q6 is under the departures.
The two that matter most are marked **(!)**.

- **(!) `others` is named and documented as something it is not** (sure).
  `parted.rs:12`, `:34-35`, `pose.rs:3638-3643`. "The pair's other meetings" are
  candidates that no span or distance has admitted. The comment carries the
  premise and no type does. This is M1's root. The same slip is likely wherever
  `found.roots` or `found.touches` is read before `Found::offer` has rung them,
  so I would look there.
- **(!) The fuzzer's judge is one-sided** (sure). `parted_fuzz.rs:236-275`. It
  asks whether an end is too short and never whether it is too long, so any
  looser bound passes it more easily. That is Q3's "gets easier as the thing
  gets worse". `if others.is_empty()` (`:269`) also turns off the check for
  places left out, on just the pairs where stopping early is the risk.
- **Two lower bounds, the greater taken, for one distance** (likely).
  `parted.rs:83`. `level_clearance` in `geom` was the one home of "a lower bound
  on the distance from a level". `s·|λ − 1|` is a second, private to this file,
  sound for every reader of the first and tighter for some.
  `line_clear_of` (`pose.rs:2475`) uses the same scaling argument a third way,
  and neither text names the other.
- **`first_clear` is a hand-written root search beside others** (unsure).
  `parted.rs:99-132`. `half_angle::sign_change` bisects as well, and `geom-core`
  has `bisect`. A bracket halved 60 times on `f64` may deserve one home. I did
  not check whether either fits.
- **Names that need the comment** (likely). In `clear_about` the pair
  `(at, outside)`, the closures `off`, `free` and `number`, and the shadowed
  `clear` (first `T`, then `f64`) make a short body slow to read.
  `outside` beside `Outside { first, second }` in `pose.rs` is one idea in two
  forms.
- **`contact` takes a closure that is told what `contact` has just worked out**
  (likely). `pose.rs:3567`. `ends: impl FnOnce(Outside, (T, T))` exists because
  the sides are read inside. The circle caller ignores the second argument.
  Reading the sides first and handing over the ends would run one way.
- **`Extreme::of_a_conic(outside)`** (unsure). `pose.rs:4131`. A boolean turned
  into `Trough` or `Crest` and back: `first` is
  `matches!(extreme, Extreme::Trough)`, and the second is built from a boolean
  into an `Extreme`.
- **A comment that defends a negative radius** (likely). `pose.rs:3501-3504`.
  Three lines say why a negative `rim` is harmless, in terms of a decision made
  sixty lines above. The argument is right (claim 1), and nothing enforces it.
- **`kind.rs:112-113`** (sure). "The foot of one that stands clear need not" is
  history: it argues against a construction that is gone.
- **Reflow** (sure). `parted.rs:33` and the doc of
  `an_arc_ends_as_soon_as_its_curve_is_clear` have a line far past the others.

## What I ran, and did not

Ran: `cargo nextest run --profile ci -p geom-brep`, 3,936 passed. The rows of
`curve_pair` and `half_angle` with their slow ones at ε 1e-6, 1e-9 and 1.37e-12,
548 passed at each. Topo's `census`, `ring_path`, touch, kiss and `half_angle`
rows with their slow ones: 627 passed at 1e-9 and at 1.37e-12, and at 1e-6 all
but the two of n7. These ran on the frozen head with my probes and mutants
compiled in, the mutants off. The probes are `curve_pair/review_b5.rs`, judged
by `review/judge.cpp`; `b5_census_sweep` in `census.rs`; and `review/bench`.

Did not run: topo's whole fast set, sweep, step-import and profile; the gates,
clippy and the doc gate; the author's own mutants, taken as stated; the author's
probe `w9_an_arcs_midpoint_by_a_small_ellipse`, though a family of my census
sweep has its shape. The judge stopped at its time limit on half of the
thin-tip arcs, and the table in M1 does not rest on that run.
