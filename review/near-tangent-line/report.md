# Review: a line's run on a plane, a cylinder or a sphere is read at its ends and its nearest point

Unit `the-line-door-refuses-a-near-tangent-line-whose-end-stands-on-the-wall`.
Frozen head `1541ba533905455c9aef5010a6a65998d4d86c1a` (checked out by
sha; `git rev-parse HEAD` agreed), diffed against `44f3cb90ad`. A full
review.

## Verdict

**APPROVE-WITH-FIXES.** No MAJOR. The rule is right and I could not make
it answer wrong: no `On`, `Stays` or `Leaves` contradicted the closed
form on 65,000 `f64` runs in the box (ε 1e-9 and 1e-6) or on 60,000
`Interval` boxes. What
it owes is on the test side and in what it says of itself: six of my
eleven mutants survive geom-brep's fast set (four of them are killed by
the two rows below), both body rows are green on the merge base, and
readings do move that the lane's account does not mention (MINOR 1, 2).

## Corrections to the dispatch

- The diff is **12 files, +769 −131**, not 13 and +787 −149
  (`git diff --stat 44f3cb90ad 1541ba5339`). The item file is not in it:
  it still reads `status: open` with no word of this unit.
- The item's 6,048 spans are in no row. `line_run_rows.rs`'s first row
  walks **1,176** spans and asserts 1,127 of them at ε 1e-9 (Style 9).
- C4 supposes the new predicate may never be asked at `f64`. It is
  asked there, whenever the nearest point reads in the gap (NOTE 2).

## Findings

### MINOR

**1. Readings that answered on the base now refuse, and an end's meeting
becomes a crossing just inside the span** (`curve_face/cross.rs`
`place_by_runs`, `curve_pair/span.rs` `place_root`; the cause is
`carrier_distance.rs:238` `run_reading`). DEMONSTRATED, sure.
A span that hugs a wall within ε from a shallow crossing at one end to
its other end: at the head both of the root's runs read `On`, so the
root is "linked to both ends, belongs to neither" (README, C5) and is
read by its chord to the near end. The computed root stands nanometres
from that end, so the chord is past the band (`Inside`) or in its gap
(a refusal). The base joined it to the near end, because the long run
ran out of budget. Both head answers follow the README's rule, so I do
not call this wrong, but it is an answer that moved to a refusal, and
C7 says none is known. Of 15,897 in-box spans ending at a crossing
(ε 1e-9): `Joined{end}` → `Inside` 46, `Joined{end}` → `Err` 8.

```
REVIEW_MODE=1 REVIEW_FILE=ends.txt cargo nextest run -p geom-brep -E 'test(zz_review_dump)'   # both trees
python3 probe/diff.py out-head/ends.txt out-base/ends.txt
1042: wall r 1, slope 1e-4, line 1e-6 inside the wall, span of 7.0 mm from the crossing to 0.99ε off
 base Ok:Isolated:Joined{end:Start,run:(6.35135426359851,6.351354265953649)}
 head Err:Method{door:LineRoots,fault:Escalated(.. Value(2.355e-9) .. "curve_pair_span_end_side")}
1096: wall r 1, slope 1e-4, line 11ε inside, span of 59 mm from 0.9ε off to the crossing
 base Ok:Isolated:Joined{end:Stop,run:(8.414272575643121,8.41427281516701)}
 head Ok:Isolated:Inside            (the root 240 nm short of the end)
```

**2. Crossings move too, not only touches, and refusals change kind at
the body** (same sites). DEMONSTRATED, sure. On 17,481 in-box general
draws the base's 606 budget refusals become 366 answers and 240 in-band
`Kappa` refusals, as the item says. Beside them 78 `Isolated` readings
change: a crossing just past an end that stands within ε now is that
end's meeting where the base read no meeting (24), an inside crossing
becomes an end's (52), and two are MINOR 1's. On my 131 body pairs (786 ops) no op
moves between built and refused, but **16 pairs change their refusal's
variant**, mostly `CurvedPierceUnsupported` → `CurvedPierceEscalated`
or `CurvedSectorSideUnsupported` or `Escalated`: a frontier that said
"not built" now says "in the band", which tells the user to do
something else. The lane's "every answer identical" holds on its 208
pairs and not here.

```
cargo nextest run -p sweep --test all --ignore-default-filter -E 'test(zz_review_bodies)'   # both trees
diff out-base/bodies.txt out-head/bodies.txt
< lean 0.0001 delta/eps 5.000e-1 crossing..0.9e: CurvedPierceUnsupported | ... (six)
> lean 0.0001 delta/eps 5.000e-1 crossing..0.9e: CurvedPierceEscalated | ... (six)
< lean 0.001 delta/eps 1.100e1 -0.9e..0.9e: CurvedPierceUnsupported | ...
> lean 0.001 delta/eps 1.100e1 -0.9e..0.9e: Escalated | ...
```

**3. No row pins which parameter each reader reads**
(`carrier_distance.rs:198` `run_on`, `:406` `run_on_plane`, `:927`
`between`). DEMONSTRATED by mutants, sure. Green on the whole fast set:
`between` reading its first parameter in place of its second; `between`
dropping an end read in the gap; `run_on` reading the end alone, against
its new doc sentence "Both of the run's ends are read"; `run_on_plane`
reading a line's end alone, which also leaves all of `curve_pair`'s rows
green though `run_on_curve` rests on it. The two rows under "Rows to
keep" turn all four red.

**4. `a_run_off_at_either_end_alone_is_off` no longer fails for what it
names** (`end_rule_rows.rs:724`). DEMONSTRATED by a mutant, likely.
With `run_reading` reading the end alone for every carrier the row is
green: the walk finds a piece's middle past `Kε` by its third level and
answers `Off` with no escalation left on the record. Its doc says "Red
with either end not asked". I did not check whether the line it used
before had the same hole.

**5. Both body rows are green on the merge base**
(`crates/sweep/tests/a_drafted_edge_trimmed_past_its_touch.rs`).
DEMONSTRATED, sure. Copied to `44f3cb90ad`, both pass. The first builds
there too, since the base's refusal window lies off the face; the second
refuses the same way. They are guards on today's bodies and show nothing
of this unit, though the file's header reads as if they did.

### NOTE

**1. `run_reading` and `between` answer `On` and `Stays` for a root that
is nowhere near the surface** (`carrier_distance.rs:238`, `:910`). By
design, and the docs say so; executed, sure. 1,622 of 17,481 runs: e.g.
a root 73 m off a sphere reads `Stays`. On the base `between` certified
the whole run and held nothing of its first parameter. Its one caller
passes a stored crossing (C2 below), so nothing is wrong today. The
premise is held by a doc sentence and a `Run` field's comment.

**2. At `f64`, `curve_face_end_run_nearest` only ever changes an answer
for a root that is off the surface** (`carrier_distance.rs:361`).
Executed, likely. With the arm that draws the monotone conclusion
removed, 40,000 `f64` runs differ only where the root is off (47 runs,
`On` → `Uncertified`), never where it is on. The argument: once the
nearest approach is past the run, the run's least point is an end, and
the end asked about in the gap already makes the run not joined. So at
`f64` it costs one decision per gap reading and can only join a run
whose root reads in the gap inside the surface. It earns its place at
`Interval` alone.

**3. Two `ResultInvalid` on base and head alike**: `cylinder ∖ block`
with the edge leaned 0.0175 or 0.1, passing 11ε inside the wall, from
5 cm below the crossing to 0.3ε off. Not this unit's. Reported so it is
not lost; I filed nothing.

**4. One failure I could not repeat**: 
`curve_pair::pose::window::oracle::each_window_reading_holds_on_a_dense_distance`
failed once, in a default-profile run of the whole crate under load, and
passed in five later runs (alone on head and base, twice with
`curve_pair` alone, and in the `ci` profile). Outside the diff. unsure.

## Per claim

- **C1 stands (executed).** Exact arithmetic on the stored numbers
  (60 digits) against 17,481 + 15,897 in-box `f64` runs at ε 1e-9, and
  as many at 1e-6 and 1e-12: with the root on, no `On`/`Stays` leaves
  the zero, no `Leaves` stays under `Kε`, no `Off` or `Uncertified` on a
  run wholly within ε. 84 readings of lines through the axis and the
  centre, runs of no length and runs told both ways, at `f64` and
  `Interval`, all as owed.
- **C2 stands (read, and the root-off answers executed).** `run_reading`:
  `cross.rs:1416` (roots the door solved, and a touch read in the zero
  band) and `pose.rs:944, 1336, 1965` through `reaches`. `graze_window`
  passes a graze read **in its gap**, a root only near the surface; its
  root is the nearest approach itself, so the run reads `Uncertified`
  and the pose refuses either way. `between`: `store.rs:391`
  `Stored::until` alone, with a stored crossing. `run_on`:
  `topo/src/boolean/face_reading.rs:192`, an apex, and it reads both
  ends. For a root only near the surface the answer is `On` (NOTE 1).
- **C3 stands (executed).** 60,000 boxes (three ε), 24 members of the
  frame, radius and line each, 33 roots across each root's enclosure:
  no member with its root on contradicts an `On`, a `Stays` or a
  `Leaves`. `Dual` and `Sym` not run.
- **C4 stands, with a correction (executed).** The conclusion is right
  where drawn. It is asked at `f64` (NOTE 2).
- **C5 stands (executed).** 50,220 in-box draws, radii to 900 m, lines
  to 800 m from their nearest point, slopes from 1e-12, every axis
  turned: `approach.least − r` errs by at most **2.3e-13 m**, and
  `distance` by 3.6e-13 m. No charge, pad or slack in the diff (read).
- **C6 stands in part (read).** No other reader of a line's run on these
  surfaces in geom-brep, topo or sweep has a rule left; the stretch
  reader probes cells and has no line rule. But the plane rule now has
  two spellings and the list of surfaces two (Style 1, 2).
- **C7 falsified at the reading, stands at the body (executed).**
  MINOR 1 and 2. No body found that builds now and did not, or the
  reverse, in 786 ops.
- **C8 stands in part (executed).** The turned assertion's row is red
  with the root read (mutant 1). The circle row is not red for its named
  defect (MINOR 4). The sweep file's second row pins today's frontier,
  not a contract: it cites its `Not yet` item, and that item does not
  name the row. Eleven mutants: five red, six green (below).
- **C9 falsified in small (read).** Style 5.

## Spec deviations

- Reported in the item: none needed. The item asked for the end's
  meeting found, and it is.
- **SILENT**: readings that move from an answer to a refusal, and from
  an end's meeting to `Inside` (MINOR 1); the refusal variants that
  move (MINOR 2); `between` no longer certifying its first parameter is
  in its doc but in no account of what the unit changes.

## Rows to keep

Both pass on the head. Beside `line_run_rows.rs`'s own `band`, `wall`,
`ball` and `passing`:

```rust
/// **`run_on` reads both ends of a line's run, and `run_reading` and
/// `between` the end alone**: a line touching a wall and a sphere, one
/// parameter `0.5ε` off the surface and the other `5ε` or `30Kε` off.
#[test]
fn a_lines_run_is_read_at_its_root_by_run_on_alone() {
    let eps = band().zero();
    let k = band().escalate() / eps;
    for (surface, s) in [(wall(1.0), 1e-3), (wall(1.0), 0.3), (ball(1.0), 1.0)] {
        let c = passing(1.0, s);
        let at = |h: f64| (h * eps * (2.0 + h * eps)).sqrt() / s;
        for far in [5.0, 30.0 * k] {
            let label = format!("{:?}, slope {s}, {far}ε off", surface.kind());
            let held_far = Run { root: at(far), end: at(0.5) };
            let asked_far = Run { root: at(0.5), end: at(far) };
            // The root is the reader's to hold: neither reads it.
            assert_eq!(run_reading(&surface, &c, held_far, band()), RunReading::On, "{label}");
            let held = between(&surface, &c, (held_far.root, held_far.end), band());
            assert!(matches!(held, Between::Stays), "{label}: {held:?}");
            // `run_on` holds nothing.
            assert!(!run_on(&surface, &c, held_far, band()), "{label}");
            assert!(!run_on(&surface, &c, asked_far, band()), "{label}");
            // The end asked about is read by all three.
            assert_ne!(run_reading(&surface, &c, asked_far, band()), RunReading::On, "{label}");
            let stays = between(&surface, &c, (asked_far.root, asked_far.end), band());
            if far < k {
                assert!(matches!(stays, Between::Undecided(Some(_))), "{label}: {stays:?}");
            } else {
                assert!(matches!(stays, Between::Leaves), "{label}: {stays:?}");
            }
        }
    }
}

/// **`run_on_plane` reads both ends of a line's run**: a line on a plane
/// at one parameter and `30Kε` off it at the other, told either way.
#[test]
fn a_lines_run_on_a_plane_is_off_at_either_end() {
    let eps = band().zero();
    let rise = 30.0 * band().escalate();
    let dir = Vec3::new((1.0f64 - rise * rise).sqrt(), 0.0, rise);
    let c = Curve3::line(Point3::origin(), UnitVec3::squared(dir));
    let plane = (Point3::origin(), Vec3::unit_z());
    for (root, end) in [(0.0, 1.0), (1.0, 0.0)] {
        assert!(!run_on_plane(plane, &c, Run { root, end }, band()), "root {root}");
    }
    assert!(run_on_plane(plane, &c, Run { root: 0.0, end: 0.5 * eps / rise }, band()));
}
```

A span for MINOR 1, if a row is wanted for what the rule now answers:
unit wall, slope 1e-4, the line passing 11ε inside, the span from the
crossing to 0.9ε off.

## Mutants

All in `carrier_distance.rs`, each against geom-brep's fast set
(`--profile ci`, 3,385 tests).

| # | Mutant | Fast set |
|---|---|---|
| 1 | `run_reading` reads a line's root too | red: `a_lines_run_from_its_root_to_an_end_on_a_plane_is_read_at_the_end`, `a_wide_root_joins_what_the_exact_root_joins` |
| 2 | nearest approach decided *inside* the run still reads as the ends | red: 3 rows |
| 3 | `between` reads its first parameter in place of the end | **green** |
| 4 | parallel arm: `Ok(_) => Pieces::Off` | **green**, and my rows too: the arm is dead (Style 3) |
| 5 | `run_on_plane` reads a line's end alone | **green** |
| 6 | nearest point within the zero answers `On` whatever the end read | red: 2 rows |
| 7 | `run_on` reads the end alone | **green** |
| 8 | `between` drops an end read in the gap | **green** |
| 9 | the parallel drift read as zero | red: `a_run_parallel_to_the_axis_reads_its_one_distance` |
| 10 | `run_reading` reads the end alone for every carrier | **green** |
| 11 | the monotone arm removed | red: `a_wide_root_joins_what_the_exact_root_joins` |

The rows above turn 3, 5, 7 and 8 red.

## Style

Questions exercised: Q1 (prose and data sweeps), Q2 (the `rg` pattern
over the touched files, and by reading), Q3 (each new and changed row,
with mutants), Q4 (prose that cited the bisection), Q5 (the module's
header against the module), Q6 (the measurements), Q7, Q8 (all of
`carrier_distance.rs`). **The three that matter most are 1, 2 and 9.**

1. **`carrier_distance.rs:279` and `:327`: the surfaces a line's run is
   read on are listed twice**, in `reads_as_a_line`'s `matches!` and in
   `line_run`'s `match`. Nothing ties them. I think either drift is
   safe today (the walk covers what `line_run` gives back), but that is
   an accident of the fallback. The cone item will edit exactly here.
   sure. Class: a predicate beside the function it guards.
2. **`carrier_distance.rs:413`: `run_on_plane` has the plane rule a
   second time** (`ends_then(.., as_the_ends, ..)`), beside `line_run`'s
   `Plane` arm, because it takes an origin and a normal and no surface.
   The unit's title is one rule in one place. sure.
3. **`carrier_distance.rs:352`, `:929`, `:930`: three arms nothing
   reaches.** `Ok(_) => Pieces::Neither(open)` needs the end's distance
   decided past the band, and every caller has read that end off first;
   `between`'s two `unwrap_or_else(walked)` and its `Unread` follow a
   test that `line_run` answers. The first would name the run budget's
   meter for a run that spent none. likely.
4. **`carrier_distance.rs:923`: `between` reads its end by a match of
   its own**, a second `ends_then` without the gap rule. It may be right
   that they differ. It is not said why they are two. unsure.
5. **Prose that still describes the walk as the only reading.**
   `carrier_distance.rs:13` ("`run_on` (`run_within`)"), `:194` (the
   same), `:207`–`227` (`RunReading` "as the walk of its pieces found
   it", "every piece certified", "the budget spent"), `:889`
   (`Between::Undecided`), `:904` ("reads the same pieces and adds the
   run's ends": for a line both read one end now). The text went stale;
   the code is right. sure.
6. **`carrier_distance.rs:304`: "decided past the root from the end"**,
   where the code takes the approach past either end. The code is the
   wider and is right. sure.
7. **`line_quadric.rs:444` with `carrier_distance.rs:361`: a quotient
   whose divisor can vanish is now decided against.** `free` is
   `−w₀·d⊥/|d⊥|²` with no pose decided first, and "parallel" is told by
   `is_bounded`, that is by `0/0`. For a direction that is parallel but
   for rounding, `free` is a finite number of no meaning and the margin
   `t − free` is decided at ε. I worked through why the answer does not
   move (the distance is then flat to rounding), and the probes agree,
   but "Float rounding" asks for the pose first. unsure.
8. **`topo/src/boolean/mod.rs:641` and
   `docs/predicate-dimension-audit.md:746`: the run's predicate names
   are listed by hand in two places**, and this unit added one to each.
   Nothing fails if the next one is added to neither. likely. Class:
   every `decision_words` arm.
9. **`line_run_rows.rs:85`–`107` and `:126`: the first row skips what it
   calls not definite and counts nothing.** A span read `Ok` and not
   definite is not looked at, and the last assertion is `joined > 0 &&
   inside > 0`. At ε 1e-9 that is 1,127 of 1,176; a coarser ε skips
   more, and the row would pass at two. The item's 6,048 and the lane's
   5,760 and 288 stand on a probe that is not in the tree (Q6). sure.
10. **`end_rule_rows.rs:597`: the turned assertion** checks the run's
    two bounds, which the `Joined` above it nearly gives already. It
    goes red with the row under mutant 1, so I cannot say it adds
    anything. unsure.
11. **`line_run_rows.rs:26`–`44`: `frame`, `wall` and `band` a third
    time**, after `end_rule_rows.rs:48` and `slack_end_rows.rs:28`, the
    frame's numbers differing. likely. Class: every `_rows.rs` here.
12. **`a_drafted_edge_trimmed_past_its_touch.rs`: the header points at
    the reading's row "for the reading alone"**, which reads as if the
    bodies showed the same thing. They pass without the unit
    (MINOR 5). likely.
13. **`carrier_distance.rs:289`–`315`: 27 lines of argument over 58 of
    code.** The argument is sound. The second and third paragraphs
    describe arms that a type could carry (the run's least point is an
    end, or is inside). Taste. unsure.
14. **`carrier_distance.rs:245`: `&ends[..1]`** says "the end alone" by
    an index into an array built two lines up in the other order from
    the field names. unsure.

## Rubric

- **Idiom and structure: 4.** One closed form in place of a budget, the
  approach shared with the quadratic's own `Moved`; the two lists and
  the second plane rule cost it the five.
- **Test quality: 3.** The four new rows are well aimed and three name
  true mutants, but six of eleven of mine survive, one changed row lost
  its defect, and the body rows show nothing.
- **Doc and comment honesty: 3.** The new docs are accurate where they
  are new; the enum and the module header still describe the walk, and
  nothing says that readings move.

## Executed, and read only

Executed, each build in a target dir outside the worktree, the base in
a second worktree of `44f3cb90ad` with its own (`Compiling geom-brep`
seen on both):

- the unit's rows (`line_run_rows`, `end_rule_rows`, `pose_rows`, 44
  tests) at ε 1e-9, 1e-6 and 1e-12: pass;
- geom-brep's fast set at ε 1e-9: 3,385 passed;
- the two body rows at the three ε on the head, and at 1e-9 on the base;
- 40,000 `f64` runs on head and base at 1e-9 and 80,000 more on the head
  at 1e-6 and 1e-12, each checked in 60-digit arithmetic; at 1e-12 my
  check's tolerance is half of ε, so it shows less there;
- 60,000 draws of the approach against exact arithmetic;
- 60,000 `Interval` boxes, about 47 million member checks;
- 84 through-axis, no-length and both-ways readings;
- 11 mutants, 11 fast-set runs, and the two rows above against five of
  them;
- 131 body pairs, 786 ops, on head and base.

Read only: `pose.rs`'s three `on` closures and `reaches`; `place_root`;
`topo`'s two callers; the stretch reader; the `Dual` and `Sym` lanes.
Not run: topo's and sweep's own suites, against the head or the mutants.

The probes are in `probe/` beside this file; the two `.rs` modules go in
`crates/geom-brep/src/curve_face/` with a `#[cfg(test)] mod` line each
(`REVIEW_OUT` names where they write), and the sweep file replaces the
unit's.
