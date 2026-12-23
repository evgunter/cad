# PR 9825, delta read 2: one walk for a run

Head `bc69dc2725`, against fix 2 (`f7c35c582`) and main (`111c03afeb`).
Read: `carrier_distance.rs` whole, `git show --remerge-diff bc69dc2725`,
the callers of `run_within_reading`, `run_on`, `run_on_curve` and
`between`, and the rows. The slow-set half (`hash:2/2`) is at the end.

## Verdict: APPROVE-WITH-FIXES

No MAJOR. 3 MINOR, 5 NOTE. No false certificate was found, and nothing
fix 2 or main's end rule decided is lost. **`between` does lose answers**:
some runs main read `Leaves` read `Undecided` here (m1), which claim 4
and the lane's brief both rule out.

## How it was measured

The three earlier walks (main's end rule, main's `between`, fix 2's level
walk) were copied beside the new one, and all four were run on the same
draws. The draws are lines, circles and ellipses lying on a plane,
cylinder, sphere, torus or cone, moved off by 0.05ε to 300ε, over runs of
1e-5 to 6 in parameter. A quarter are also read at `Interval`, with each
end a point or an enclosure of half-width up to 1e-4.

`f64` runs: 570,864 at ε 1e-9, 808,146 at 1e-6, 399,504 at 1e-12. A second
draw starts each run at a true root of the distance, as `between`'s
caller does.

## The claims

1. **On and Stays are certificates: held.** No run read on had a sample
   past the zero (601 points), at `f64` or over the whole span of the
   boxes. By inspection: a middle in the gap is noted at any level, a
   middle with no distance is noted, and either keeps the run from `On`.
2. **Off and Leaves rest on a point read: held.** None was read on a run
   whose samples stay inside Kε. (`RunReading::Off` also covers an
   uncertified run with an end in the gap, as main's rule says.)
3. **Alike from either end: held.** The carrier turned end for end gave
   the same reading, diagnosis aside, on every run, `f64` and `Interval`.
   The middles are `(a + b)·0.5`, which is exact under negation and
   exchange, so both directions read the same points.
4. **Nothing decided is lost: false for `between` (m1).** It holds for
   the rest: every run on in any of the three walks is on here, and every
   run off in fix 2's walk or in main's end rule is off here. That no
   certificate is lost to the order is also an argument: `On` needs the
   whole tree read, and the tree is the same in either order.
5. **A settled gap piece hides no off point: held.** No run fix 2 read
   off, where every gap piece was halved, was lost. The rule finds more:
   20 further runs read off at ε 1e-9, on the pieces it saves.
6. **The record: held for `between`; not as stated for the end rule's
   `On` (n1).**
7. **No caller needed two walks: held, by inspection.** No caller tells
   "stopped at the first gap" from "ran out". The cost is n2.
8. **The merge: held for code, rows and counts.** `cross.rs`,
   `revalue_corpus.rs` and `torus_ring_rows.rs` are main's text exactly.
   One doc became untrue (m2), and one sentence went that still held (n1).

## MINOR

### m1. `between` reads `Undecided` on runs main read `Leaves` (sure)

DEMONSTRATED. `carrier_distance.rs`, `walk_pieces`, for `between`.

Main went depth first from the run's lower parameter, so it halved toward
that end until it read a point almost at it. The level walk stops at the
fifth halving, and `between` never reads the ends themselves. So a run
whose lower end stands decided off can now go unread as off. It shows
most over a box: where the other end is a wide enclosure, every middle
carries a share of that width, and only middles much nearer the sharp end
decide.

Runs from a true root, ε 1e-9:

| | main `Leaves` | lost here | gained here |
|---|---|---|---|
| `Interval` | 24,823 | 754 | 3,250 |
| `f64` | 14,008 | 29 | 1,383 |

Every lost box run has its far end at the lower parameter. The furthest
off among them reaches 432ε. The `f64` losses printed are all marginal,
within 1% of Kε. The first draw shows both at all three ε
(box: 1,371 at 1e-9, 92 at 1e-6, 2,263 at 1e-12; `f64`: 67, 95, 49).

The gains outnumber the losses, and main's answer depended on direction
(third column of the table below). But these are answers lost, and the
caller turns them into refusals: `face_reading.rs`'s `on_the_trim` skips
a member on `Leaves` and refuses on `Undecided`. Its unread-member
question ("unless the span leaves the surface before it can come near
it") asks about just such an end.

**Not shown on a body.** I have no Boolean that answers on main and
refuses here (unsure that one exists in the corpus).

A pose, ε 1e-9: a line through a plane's origin at slope 30ε, the plane
turned 0.7 rad so that a wide parameter shows in the distance. The root is
`0 ± w`; the far end is the point 1 m along, 30ε off.

| w | main, far end at −1 | main, line turned, far end at +1 | here, both |
|---|---|---|---|
| 0 | `Leaves` | `Leaves` | `Leaves` |
| 1e-7, 1e-6 | `Leaves` | `Undecided` | `Leaves` |
| 1e-5, 1e-4 | `Leaves` | `Undecided` | `Undecided` |

As code (it prints `Undecided(Some(..))` at this head for w = 1e-5):

```rust
let (sin, cos) = 0.7_f64.sin_cos();
let (n, level) = (Vec3::new(sin, 0.0, cos), Vec3::new(cos, 0.0, -sin));
let slope = 30.0 * eps;
let dir = level * (1.0 - slope * slope).sqrt() + n * slope;
// `plane` through the origin with normal `n`, `line` through the origin
// along `dir`, both at `Interval`
let root = Interval::from_bounds(-1e-5, 1e-5);
let far = Interval::from_bounds(-1.0, -1.0);
assert!(matches!(between(&plane, &line, (root, far), band), Between::Leaves));
```

### m2. `RunReading`'s docs now say less than the type carries (sure)

BY-INSPECTION. The enum is now "as the walk of its pieces found it", `On`
is "every piece of the run certified", and `Off` is "a point the walk read
decided past". Two readers return the type without the walk:

- the end rule's own first question, which answers `Off` from an end
  before any piece is read;
- `line_run_from_a_root` and `end_reading`, which read one point. A line
  on a plane is `On` with no piece certified.

Main's wording ("every point of the run", "a point of the run decided
past the zero") was true of all three.

### m3. A run's spent budget and its gap now share one answer (likely)

DEMONSTRATED for the reading, BY-INSPECTION for the message. Main's
`between` answered `Undecided(None)` when its budget ran out, unless a
piece had settled in the gap. Here any gap middle on any level gives
`Undecided(Some(diag))`. In the second draw that moved 8,040 of 65,223
`f64` runs, and 69,060 of 131,399 box runs. The caller words the two
differently: `None` is `TrimUnread::Stretch` ("cannot yet settle whether
the edge stays on that face"), and `Some` is `TrimWhy::InBand`, a measured
margin.

The lane's brief asks for this diagnosis, so the choice is not in
question. But over a box a gap middle often means only a wide enclosure:
in m1's pose the quoted margin runs from −4.9e-6 to +4.9e-6, against a gap
of 1e-9 to 1e-8. Nothing in the doc or the PR says the refusal moves.

## NOTE

- **n1. The two callers keep opposite records for one `On` (sure).**
  DEMONSTRATED. The end rule splices an `On` run's escalations. Of 71,134
  such runs, 34,740 left some `curve_face_end_run` escalation, from pieces
  whose bound did not decide and whose halves then did. `between`
  supersedes the same ones on `Stays`. Main's doc gave the reason ("a
  piece whose bound did not decide is halved, and a definite answer rests
  on the halves"), and this merge deleted that sentence. By it, the end
  rule's record holds escalations its answer does not rest on. The end
  rule's behaviour is main's and unchanged; with one walk the two rules
  now stand in one file with no reason given for the difference.
- **n2. The cost (sure).** DEMONSTRATED. Mean pieces read per uncertified
  run:

  | ε | main's end rule | fix 2 | here |
  |---|---|---|---|
  | 1e-6 | 22.1 | 62.9 | 35.7 |
  | 1e-9 | 30.3 | 62.9 | 48.7 |
  | 1e-12 | 35.6 | 62.9 | 57.0 |

  Runs read on cost the same in all; runs read off cost about 1.2. The
  readers that only ask `== On` (`run_on`, `run_on_plane`,
  `run_on_curve`, `run_within`) gain nothing past the first gap middle,
  since `On` is already out of reach there.
- **n3. One predicate name asks two questions (sure).** BY-INSPECTION.
  `curve_face_end_run` decides a piece's bound against the zero, and the
  bound times `zero/escalate` against the escalation. The margin recorded
  for the second is a tenth of a length. Main had this in `between`
  alone; the end rule's stream now carries it too.
- **n4. `between`'s doc overstates the end rule (sure).** "Reads the same
  pieces" is untrue on a cone, where `run_reading` is `Unread` and reads
  none.
- **n5. A fuzz red that is not this delta's (sure).**
  `the_forced_ladder_contradicts_no_oracle` failed in 2 of about 190 runs.
  `CAD_FUZZ_SEED=0x7d7430277ef8ff75` fails it here, and fails it alike
  with main's end walk switched in ("a count on an extreme in the zero
  band", radius 80.2 at ε 1e-12). I found no item naming it as a red.

Rows run, geom-brep `curve_face` and `curve_pair` with my probe compiled
in (776 rows): at 1e-9 the one red is my probe's own (the name census
reads its file). At 1e-6 the further reds are `no_certified_miss_on_a_graze`,
`certified_torus_answers_hold_against_the_true_distance` (both in the PR
body) and `each_window_reading_holds_on_a_dense_distance` (open items
hold it; it passed on a second seed). At 1e-12, only n5's.

## Style

Exercised: Q1, Q2, Q4, Q5, Q7, Q8. Q3 is left until the rows are written.
The two that matter most are marked.

- **s1 (matters most, Q1, sure). Three enums for one answer.** `Pieces`
  {`On`, `Off`, `Neither(diag)`} and `Between` {`Stays`, `Leaves`,
  `Undecided(diag)`} are the same type under two spellings, and
  `between`'s match only renames. `RunReading` is the third, with
  `Unread` added. Each has its own prose for what no diagnosis means, and
  the three do not quite agree: `Between::Undecided` lists a surface with
  no distance, `Pieces::Neither` a point with none, `RunReading` both, in
  two variants.
- **s2 (matters most, Q7, likely). A breadth-first walk written through
  the depth-first core.** `walk_pieces` calls `bisect_within`, never
  returns `Halve`, builds its own next level, checks the budget itself,
  and then holds an `unreachable!` for the core's refusal.
  `geom_core::bisect`'s header still says pieces are "read depth first".
  What is used of the core is a counter and a loop.
- **s3 (Q8, sure). The walk is described twice.** `run_within`'s doc still
  gives the bisection, the reach of a piece and its bound in full, and
  then says "the pieces are read by `walk_pieces`", whose doc gives them
  again. The next change to a piece's rule has two places to make.
- **s4 (Q2, likely). `neither` and the two flags.** `widest_gap`,
  `level_gap` and `unread` are reconciled by a closure, a filter and a
  match arm that together say "no diagnosis where a middle was unread".
  I had to work the cases out by hand. No surface here gives a distance
  at one point of a run and none at another, so the arm is unreached.
- **s5 (Q5, sure). `END_RUN_BUDGET` names one of its two causes.** Its
  doc now covers any run with no diagnosis, but the key a refusal quotes
  is still `…_budget`, and `pose.rs:843` still says "not certified within
  its budget".

## Runs: topo and sweep, slow set, `hash:2/2`

On `bc69dc2725`, default ε, opt 2 with line tables, each test capped at 30
minutes, four at a time: **1079 run, 1066 passed, 12 failed, 1 timed
out.** The log names no `curve_face_end_run` predicate.

Ten reds are in the PR body's list for `f7c35c582`:
`every_sphere_offer_passes_just_below_it`,
`an_hourglass_touches_at_the_apex_alone`,
`a_tool_face_grazing_the_holding_face_…`,
`other_spins_and_steeper_tilts_…`, `p10_the_sliver_family`,
`a_ball_scraping_the_wall_…`, the thin-faces corners row,
`every_door_s_slit_…`, `asymmetric_keels_…`, and the needle cavity.

Three are not in it. Each is main's, by an item on main; I did not run
main myself.

- `a_near_right_angle_drum_pair::the_unions_ask_refuses_where_the_stuck_wall_meets_the_row`:
  "got Embedded". Open:
  `work/embedwalk/main-red-the-drum-unions-ask-now-answers-embedded.md`,
  which records the same first line on main `2a915dcfc3`, a commit this
  merge holds.
- `a_boxed_plates_volume_holds_every_members_exact_volume`: the profile
  refuses at `ArcSpan` over a boxed radius. The item is closed:
  `work/scalar/main-red-a-boxed-circle-refuses-its-own-profile-where-its-radius-moves-by-a-tenth.md`,
  PR 10043's, mended on main by PR 10177 after the main merged here. It
  should go with the next merge of main.
- `the_fin_crown_winds_as_a_solid::every_poked_crowns_crossing_faces_are_never_read_embedded`:
  timed out at 1800 s. Open:
  `work/embedchart/two-faces-that-share-a-vertex-alone-and-touch-anywhere-in-the-band-spend-the-pair-budget.md`,
  which has it passing on main in 4,908 s.
