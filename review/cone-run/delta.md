# Delta review: the cone's run after its fix pass

Unit `a-line-beside-its-touch-on-a-cone-reads-no-meeting-at-the-end`,
frozen head `a66dada900bead5555b094eb7be71f77bc54e5ee`
(`oneround/cone-line-run-wip`), holding main at `3f11449ae9`. Read as
`git diff 3f11449ae9...a66dada900` beside `review/cone-run/report.md`
(`c2c7c58071`), whose finding numbers are used below. The lane's account
is `analysis/oneround/cone-line-run/BODY.md` at `24feffb342` ("the
body"); what it says was treated as claimed.

## Verdict

**APPROVE-WITH-FIXES.** The first review's MAJOR is cured, and as a
class. No end is held by an apex that should be refused, no end in the
gap is joined, no body is lost outside the six the lane names, and every
built body's volume is right by an oracle of my own. What is owed is
small: one sentence of the body is false (the surviving mutant does
change answers, at `Interval`) and wants a row, one row asserts nothing
off ε 1e-9, and one NaN refusal of the first review's m1 is left.

## Findings

No MAJOR.

### MINOR

**dm1. `cone_run_rows.rs`, the level line's rows; the body, "The one
that drops it for a level line survives, and changes no answer".
DEMONSTRATED. Confidence: sure.** `ConeLine::level` holds a run by two
bounds of its own, and they are tighter over a box than the end's own
reading (`implicit_residual`). So over a box the return is reached with
the end read in the gap: 314 of 87,422 boxed level runs that `level`
holds, at each ε. The code passes that reading on and answers neither
way for all 314. Under the mutant 220 of them read as staying or on.
`f64`: 0 of 101,120, so there the sentence is true. The answer the
mutant gives is true of every line enclosed; what it breaks is the gap
rule (D3), and no row holds it.

```
python3 review/cone-run/probes/delta_mutants.py <pristine carrier_distance.rs> <pristine cross.rs> D11
D11 the lane's survivor: a level run's end in the gap dropped
  eps 1e-9:  SURVIVES (all rows green) | ... 87422 over boxes, 314 with the end not read on, 220 of those read as staying or on
  eps 1e-12: SURVIVES (all rows green) | ... 220 of those read as staying or on
pristine, the same probe: ... 314 with the end not read on, 0 of those read as staying or on
```

A row the fix can lift, one of the 314 with its numbers in ε. Run here
as `probe_level_row`: green on the head at 1e-9, 1e-6 and 1e-12, red
under the mutant at 1e-9 and 1e-12 (it reads `On`):

```rust
/// **A level run its bounds hold, whose end's own box reads past the
/// zero, joins neither way** (C5).
///
/// Mutant: the end's reading dropped where the bounds hold, red (on).
#[test]
fn a_level_run_whose_end_is_not_read_on_joins_neither_way() {
    let eps = band().zero();
    let iv = |x: f64, w: f64| Interval::from_bounds(x - w, x + w);
    let p = |x: f64| iv(x, 0.0);
    let frame = Frame::new(
        Point3::new(p(0.0), p(0.0), p(0.0)),
        Vec3::new(p(0.0), p(0.0), p(1.0)),
        Vec3::new(p(1.0), p(0.0), p(0.0)),
    );
    let surface = Surface::Cone { frame, half_angle: geom::HalfAngle::fixture(p(0.2)) };
    let w = 0.3 * eps;
    let from = Point3::new(iv(0.0, w), iv(0.430_867_248_570_956_6 * eps, w), iv(0.0, w));
    let dir = UnitVec3::squared(Vec3::new(p(1.0), p(0.0), iv(0.0, 1e-18)));
    let run = Run {
        root: p(-0.153_199_856_521_495_05 * eps),
        end: p(0.208_926_275_690_300_37 * eps),
    };
    let read = run_reading(&surface, &Curve3::line(from, dir), run, band());
    assert!(matches!(read, RunReading::Uncertified(Some(_))), "{read:?}");
}
```

**dm2. `crates/sweep/tests/a_block_edge_ending_at_a_cones_wall_beside_its_rim.rs:217`,
`a_block_whose_edge_passes_the_rim_beside_its_crossing_builds_clear_of_it`.
Read. Confidence: sure.** The row's whole body is under
`if zero == 1e-9`. At any other ε it asserts nothing and is green, and
the body counts it among the rows run at three ε. Its doc says so ("is
not read here"), so this is honest and thin: the pose "that the first
text lost" is held at one ε.

**dm3. `carrier_distance.rs`, `ConeLine::on_side` (the slope) on a line
along the cone's own axis: the first review's m1, half left.
Demonstrated. Confidence: sure.** A line in the apex's plane now reads
(`level`), and a line parallel to the axis off it. A line on the axis
itself has `ρ = 0`, its slope is `0/0`, and the run refuses with
`MarginDiag(Invalid)` on `EndRunRead::Run`: 15 of 120,000 fuzzed runs at
ε 1e-6 that are within the zero throughout, none at 1e-9 or 1e-12 (the
axis is within ε of the cone only on a needle, 1e-6 rad here, within a
metre of its apex). A refusal, with a NaN for its margin. E.g. the cone
of 1e-6 rad about `z` at the origin, the line from `(0, 0, 0.3029…)`
along `z`, the run `(3e-5, 0)`.

### NOTE

**dn1. At the box's edge a dip to 1.74 ε reads on, at ε 1e-12.** Of
1,607,593 near-ruling dips asked at 1e-12, 63 read on; their exact
depths run 0.96 to 1.74 ε, so at most 7.4e-13 m past the zero, where the
kernel's own floor for rounding at the box's edge is 1.78e-12 m
(`ADMISSION_FLOOR`). 43 of the 63 stand over 500 m from the apex. None at
1e-11 or above. This is the ends' own rounding, not the old defect (2 to
8.8 ε), and is what the band's gap is for. Confidence: likely.

**dn2. What `cross` answers moves more than the body's bodies show.** Of
30,000 spans at ε 1e-9, main against this head: 1,035 that main answers
are refused, 530 that main refuses are answered, 576 answers change
(an inside root or none becomes a joined end). Of the 1,035, 1,032 have
an end in the gap, by the gap rule as PR 9793 put it; the other three
have an end within the zero that main gave no meeting and no refusal
(0.5, 0.99 and 0.99 ε off), which is main's silence ended. The body says
this in words ("a cone now answers to both"); the count is here. No body
was lost to it (D3, D4). Confidence: sure.

**dn3. The six's refusal says "away from that face's edges".** They
refuse as `CurvedPierceUnsupported { trim: None }`, which prints "an
edge of the first operand touches or crosses a curved face of the other
operand away from that face's edges, and the Boolean cannot yet settle
where or whether it passes through. Recourse: move the geometry". The
recourse works (moving the block some tens of ε takes the rim out from
between the end and the crossing). The place is wrong: the event is at
the rim, some 50 ε from the end. A cylinder gets the same words on main
in the same pose, so this is SPLICE's row's, not this unit's.
Confidence: sure.

**dn4. Refusals change their kind.** Of 2,663 operations refused on both
trees at ε 1e-9, 304 refuse differently: 100 that named a tolerance
(`Escalated`, `CurvedPierceEscalated`) now say `CurvedPierceUnsupported`
(move the geometry), 8 go the other way, 56 pass from one escalation to
another, 140 move to or from an open conic section's refusal. Not chased one by one. Confidence: likely.

**dn5. `cone_reach`'s allowance for a foot (`− Kε`) is held by no
geom-brep row** (my mutant D2 survives). It is main's line, not new
here; the new lesser-of-two-lengths is held (D1 red). Confidence: sure.

**dn6. The body's "rounds by at most 2.1e-13 m where it is asked"** is
borne out with room: over 3,000 rows at ε 1e-12 against 50 digits, the
whole line's least read from the end is off by at most 6.2e-14 m where
both the end and the least stand within the escalation, and the ends by
8.8e-14 m as before. Where the end is far off it rounds by up to
3.5e-11 m, and is not asked there (the end reads off first). A line
exactly as steep as the cone gives it `−∞` (a refusal).

## The first review's findings

| First review | Now |
|---|---|
| M1 `lowest` decides on rounding | cured (D1) |
| m1 quotients with no pose | the apex's plane and a line beside the axis: fixed (0 NaN refusals in 240,000 runs at 1e-9 and 1e-12). On the axis itself: left (dm3) |
| m2 slope signs unpinned | the cylinder's has a row (`a_line_not_told_from_the_axis_is_read_by_its_falls`; my D13 goes red on it); the sphere's slope is gone (`None`) |
| m3 "no answer moves" | the body now says what moves |
| m4 F63 "no verdict rests" | F64 now says an answer can become a refusal, and how. Measured here: 0 differences in 240,000 runs at 1e-9 and 1e-6, 2 in 120,000 at 1e-12 (refused as one stretch, on as a split, at 1.002 and 1.072 ε, both outside the box) |
| m5 stale cone assertion | re-aimed at the cone's own rim, which is unread (my D10 goes red on it) |
| n2 a refusal with no name | `Between::Undecided`'s doc now names it |
| n3 `ends_agree` reached by no caller | kept, with the reason; holds |
| n4, n5 | not theirs; not re-run |

## Per claim

- **D1 stands (executed).** The first review's grid: 0 of 2,016 at each
  ε (it was 8 at 1e-12). The dense search as it was: 0 of 200,000 at
  each of 1e-12, 1e-11, 1e-9, 1e-6 (it was 289 and 2). Widened to half
  angles 1e-6 to 1.5 rad, slants 0.01 to 1,500 m, slopes 1e-6 to 1, ends
  −0.9 to 0.9 ε off, either way along the line: 0 at 1e-11 (588,689),
  1e-9 (588,689) and 1e-6 (522,893); 16 of 588,411 at 1e-12, each
  0.96 to 1.15 ε deep and 740 to 1,490 m from the apex. Near a ruling
  (slopes 1e-9 to 1e-5), runs held inside the box: 63 of 1,607,593 at
  1e-12 (dn1), 0 of 1,422,753, 956,813 and 245,301 at the other three.
  Every "on" was judged by `exact_dip.py` at 50 digits. Fuzz, 360,000
  runs at three ε, each also with the split forced: 0 unsound.
- **D2 stands (executed).** 180,000 spans on lines at or beside an apex
  (0 to 30 ε aside, 0 to 1 rad off a ruling, ends at chosen elevations
  from 0.3 to 100 ε or at 3 ε to 1 m, both nappes, start at the apex or
  before it): 6,465 ends held by the apex, every one with the line
  within the zero from the apex to the end by the oracle; 0 ends in the
  gap answered; 0 ends within the zero held by nothing. By reading: the
  apex's parameter is held to the span (`param_within`), a run from it
  is always split there so its own point is read, and `topo`'s reader of
  the apex places it by the same run, so the two agree. On bodies the
  held ends that build are those at the apex (0 and 0.9 ε): 293
  operations, all right, the same as main. At 50 ε past, 0.01 rad off,
  nothing builds on either tree.
- **D3 stands (executed).** 300,000 runs to an end 1.2 to 9 ε off, both
  ways along the line: 0 joined at `f64`, 0 at point `Interval`s. Over
  wider boxes the one hole is dm1's, which the code closes and no row
  holds. The named refusal is true: the end is 5 ε off, the kernel
  cannot say whether it is on, and `cross` escalates on the end's own
  reading (`EndRunRead::At`), as it does on a plane on main. A body
  reaches it only with an edge ending 1 to 10 ε off a cone, which is
  nobody's drawing and is an import's noise at ε 1e-6. On bodies it
  costs nothing: 1,024 operations with the block's edge ending 2 or 5 ε
  off the wall, at the rim and half way up, at each of the three ε,
  refuse on main too (`Escalated`), every one.
- **D4 stands (executed, a sample of my own).** Below.
- **D5 stands (read; rows executed).** Below.
- **D6: the survivor's ground is false at `Interval` (dm1); 11 of my 13
  go red.** Below.

**D4.** The lane's rim bodies (its `Stand` and `placed`, copied) on a
grid of mine, and an apex family of mine (a cone of radius 1, the
block's edge along or 0.01 to 0.3 rad off a ruling, through the apex or
0.5 or 30 ε aside, ending 0 to 5,000 ε past it, both ways), the same
file on both trees. The oracle is mine and reads neither the kernel nor
the lane's: the block's slices square to the axis, each a convex polygon
cut by the solid's disc in closed form, by Gauss's rule.

| ε | family | operations | built on main | built here | lost | a volume off by over 2e-6 m³ |
|---|---|---|---|---|---|---|
| 1e-9 | rim | 1,152 | 32 | 110 | 6 | 0 |
| 1e-9 | apex | 1,920 | 293 | 293 | 0 | 0 |
| 1e-9 | ends in the gap and within it | 1,536 | 0 | 120 | 0 | 0 |
| 1e-12 | rim (a third) | 384 | 8 | 30 | 2 | 0 |
| 1e-12 | apex (a third) | 640 | 76 | 76 | 0 | 0 |
| 1e-12 | ends in the gap and within it | 1,536 | 0 | 96 | 0 | 0 |
| 1e-6 | rim (a third) | 384 | 8 | 38 | 2 | 0 |
| 1e-6 | apex (a third) | 640 | 68 | 68 | 0 | 0 |
| 1e-6 | ends in the gap and within it | 1,536 | 0 | 120 | 0 | 0 |

All ten lost are the block less the frustum, `past = 1`, `yaw = 0`,
`over = ±0.5`: the lane's shape, and one of them is its own row's pose.
Main's answers for them were right by my oracle, so "six right answers
are lost" is exact. At 1e-6 the volume check is weak (ε times the faces'
area is of its size). The refusal is honest in kind: the rim's meeting
with the edge is the event and no reader places it, on any surface. What
it asks is dn3.

**D5.** Every reader that takes a run's answer, on a cone:
`run_clear_of_boundary` (`face_reading.rs:1003`) asks `reach_over` and
`foot`, and decides its ball inside the reach, so a reach of no positive
length reads "not clear", never "clear". `Walk::read_run`
(`carrier_touch.rs:443`) asks `reach_over` for the whole window, and its
pieces ask `piece_curl`, which gives a bend only where the reach less
the piece is decided positive, and `RunWalk::visit`
(`stretch_reading.rs:413`), which takes a piece only where its distance
is decided under the reach. So a run that may come to the apex is held,
not misread. `off_face` (`carrier_touch.rs:135`) still gates on `reach`,
so a window on a cone localizes nothing, as the page says. The reach
itself is right: the lesser of the foot's distance from the axis and its
height over the apex's plane is the distance to the cone's medial axis
(the axis and that plane), and each changes by no more than the length
moved. The far nappe: a foot there is on the carrier and the face's
region puts it out; one row holds it for one cap. The crossing at an
apex places the apex by `place_root` with the same run reading that
`owed_ends` asks, so an end the apex holds is the one that reading joins.
Rows: `topo`'s `face_reading_rows`, `stretch_reading`, `carrier_touch`
(65) at 1e-9, 1e-6, 1e-12: green.

**D6. Mutants of mine, 13, against `cone_run_rows`, `end_rule_rows`,
`line_run_rows` and `owed_ends_rows` at ε 1e-9 and 1e-12**
(`out/delta-mutants.txt`, `probes/delta_mutants.py`). Red: D1 the reach
as the greater of the two lengths; D3 the apex holding an end whose run
is only not read off; D4 the whole line's least read from the root; D5 a
level run held by its upper bound alone; D6 the level run's least height
taken as its greatest; D7 the foot put on the far side; D8 and D12 the
fall to the least with a sign turned in its denominator, or added; D9
the split's crossing not held to the run; D10 any curve's run on a cone
read as a line's; D13 the cylinder's slope negated, which survived the
first review. Survive: D2 (dn5), and D11, the lane's own survivor,
which is dm1. The four mutants the lane ran in `topo` were not re-run
(each costs a `topo` build).

## Spec deviations

- The gap rule and the end pass reaching the cone: reported (the body,
  "An end in the gap, and an end at the apex").
- Six bodies lost: reported, with the tracker row.
- `foot`, `reach_over` made public for `topo`: reported.
- The rim row holding one ε only: reported in its doc, SILENT in the
  body's count of rows (dm2).
- The NaN left on the axis (dm3): SILENT.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q6, Q7. The two that matter most
are marked ★. Of the first review's nineteen: 2, 3, 5, 6, 9 and 10 are
answered (one elevation, no nappe re-read, one `reads`, no `ConeLine`
built to ask `is_none`, the stale sentences, needles in the rows); 1 is
answered where it counted (the false sentence is gone); 4, 14, 15 and 17
stand.

1. ★ **Q2, Q3.** The body's mutant paragraph argues a survivor away
   ("changes no answer: that return is reached only where…") where a
   count would have shown 220. The same shape as the first review's ★1:
   a claim about every input, defended in prose. Probably not the last.
   Sure.
2. ★ **Q6.** The body's counts (5,376; 8,064; 6,048; 12,240; 196; the 18
   and the 247) come from probes that are not in the tree, and the three
   sweep rows hold nine poses of them. My sample reproduces the picture,
   so nothing is wrong; nothing keeps it right either. Likely.
3. **Q3.** `…/a_block_edge_ending_at_a_cones_wall_beside_its_rim.rs:217`:
   `if zero == 1e-9`, a float compared for equality to pick the one ε
   the row means (dm2). Sure.
4. **Q7.** `carrier_distance.rs:724`, `level`: `from.1`, `to.0`, `to.1`
   for a height and a distance from the axis, and `over` and `under`
   each bound twice (a length, then its reading). Twelve lines that took
   me longest of the new code. Likely.
5. **Q7.** `carrier_distance.rs:514`, `Stretch<T, D, S, L>`: still four
   parameters, `lowest: || None` on two of three users (`:474`, `:492`)
   and now `slope: None::<fn(T) -> T>` on the third (`:491`). Likely.
6. **Q7.** `carrier_distance.rs:691` and `:713`: a `match` whose first
   two arms return and whose last is `_ => {}`, then thirty lines later
   `(Between::Stays, other) | (other, _) => other`. Unsure.
7. **Q1.** `foot` is a function and, at each of its three callers in
   `topo`, the name the result is bound to (`face_reading.rs:1006`,
   `stretch_reading.rs:494`, and `carrier_touch.rs`'s walk beside a
   `foot` field of another meaning). Unsure.
8. **Q1.** The cone's slope (`on_side`) is still its own formula beside
   `implicit_gradient`, and is where dm3's `0/0` lives. Likely.
9. **Q4.** `carrier_distance.rs:1304` and `:1317`: two doc lines run on
   past the page's width where sentences were spliced in. `cross.rs`'s
   `owed_ends` now takes seven parameters, one of them an `Option` that
   one of its three callers fills. Unsure.
10. **Q3.** `a_dip_in_the_gap_under_a_needle_cone_is_not_on` is the four
    cases of the first report, as lifted. What holds the class at `f64`
    is that row and `a_run_on_a_cone_reads_the_dip…` (my D12); D4 and D8
    die only at `Interval`. Unsure.
11. **Q4.** `stretch_reading.rs`'s and `carrier_distance.rs`'s headers
    now say what a cone's reach is, in the present tense, and
    `geom-brep`'s README lists what is left. Good, and said so.

## Rubric

- **Idiom and structure: 3.** One elevation and one `reads` now; the
  closure struct and `level`'s tuples are as hard to read as before.
- **Test quality: 4.** 11 of my 13 die, every one of the first review's
  survivors has a row, the apex and gap rows are aimed at the rule; one
  row silent off 1e-9 and one hole at `Interval`.
- **Doc and comment honesty: 4.** F64 and the body say what moves and
  what is lost; one false sentence (dm1).

## Executed, and read

Executed, head in its own worktree and target dir (`Compiling geom-brep`,
`Compiling topo` confirmed), main at `3f11449ae9` in a second with its
own; one build at a time:

- `probe_lowest_decides`: 2,016 dips at ε 1e-12.
- `probe_lowest_dense` + `exact_dip.py`: 12 runs, 7,321,142 dips asked
  in all (800,000 as before, 2,288,682 widened, 4,232,460 near a ruling,
  and a first near-ruling pass thrown away for runs outside the box).
- `probe_fuzz_f64`: 360,000 runs, each also split; `probe_apex_ends`:
  180,000 spans; `probe_gap_ends`: 300,000 runs at `f64` and `Interval`;
  `probe_cross_joined`: 100,588 spans (1,115 joined ends, 0 wrong);
  `probe_interval_members`: 9,000 cases, 24 members each, 0 violations;
  `probe_level_open`: 400,000 at each ε.
- `probe_dump_arith` + `exact_check.py`: 3,000 rows at 1e-12.
- `probe_cone_transcript`: 30,000 spans, main and head.
- 13 mutants × 2 ε.
- Bodies: 9,728 operations on each tree (the table).
- The unit's rows on the head at 1e-9, 1e-6, 1e-12: `geom-brep` 50
  (`cone_run_rows`, `end_rule_rows`, `line_run_rows`, `owed_ends_rows`);
  `topo` 65 (`face_reading_rows`, `stretch_reading`, `carrier_touch`).
  `sweep`'s three new rows at the default ε: green.
- The fast set of the two modules the delta touches, on the head at the
  default ε (`cargo nextest run -p geom-brep -p topo -E
  '(test(/^curve_face::/) | test(/^boolean::/))'`, my probes left out):
  1,518 run, 1,517 pass, 1 fails:
  `boolean::refusal_routes::offer_rows::every_withdrawn_tolerance_stays_withdrawn`
  (`transverse_frame_reach_past_tangency`, a cylinder and a sphere: "at
  4.95e-10 the withdrawn offer meets MarchRefuses(…): Pass"). It fails
  the same way on main at `3f11449ae9`, run there by me, so it is not
  this head's; whether it is this box's or main's I did not chase. The
  whole fast set of the two crates I started twice and stopped at about
  1,500 of 10,523 (no failure by then) for time; `sweep`'s was not run
  beyond the unit's three rows and my bodies.

Read only: `pose.rs`'s cone read, `face_reading.rs`, `carrier_touch.rs`,
`stretch_reading.rs`, the ledger row F64, the README line, the body. Not
run: the slow sets, the lane's four `topo` mutants, `clippy`, bodies with a chamfer or two cones, `Interval`
bodies.

Probes: `review/cone-run/probes/delta_probe.rs` (mounted as a child of
`carrier_distance`, with a test-only flag that forces the split),
`delta_body_probe.rs` (mounted in `sweep`'s `tests/all.rs` on both
trees), `delta_mutants.py`, `compare_bodies.py`; outputs in
`review/cone-run/out/delta-*`. The raw rows of the bodies, the two
transcripts and the arithmetic dump (some 12 MB) are not committed; the
summaries of them are (`delta-bodies-summary.txt`,
`delta-cone-transcript-summary.txt`), and the probes reproduce them.
