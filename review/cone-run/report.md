# Review: a line's run on a cone, read in closed form

Unit `a-line-beside-its-touch-on-a-cone-reads-no-meeting-at-the-end`,
frozen head `0143235b60684ac2cd1eef2e5b7312e1deb1d72b` on
`oneround/cone-line-run`, against `4bfd9e8e6d932e93c5e91c97d996c58313626c74`.
`git rev-parse HEAD` was the frozen head when the review began.

## Verdict

**NOT-MERGEABLE-AS-IS**, for one narrow MAJOR. The closed form, the
split at the apex, the `Interval` readings and the cylinder's and
sphere's new reading all held under everything run here. One clause, the
whole line's least (`lowest`), decides at `f64` on a number that rounds
by thousands of ε_min, and at ε 1e-12 it reads a run "on" that dips up
to 8.8 ε off the cone. It is not seen at ε 1e-10 or above.

## Findings

### MAJOR

**M1. `crates/geom-brep/src/curve_face/carrier_distance.rs`,
`Stretch::read` (the `lowest` clause) and `ConeLine::on_side`
(`lowest`). DEMONSTRATED. Confidence: sure.**
Where a run's least point reads in the band's gap and is inside the run,
the run is read as its ends are if `lowest` is not under the zero. At
`f64` `lowest = m·turn/s − h·sin α` rounds by up to 1.6e-9 m over the
session box (8,000 ε_min, measured against 50 digits), since `m` is a
quotient by the line's rate across the axis, which is `sin α` for a line
near a ruling. So a dip in the gap reads `On` (`run_reading`) and `Stays`
(`between`). The doc's sentence "At `f64` … no answer for a root on the
surface turns on either" is false. With the clause off (mutant M1 below)
every such dip reads neither, and the unit's own `Interval` row goes red,
so the clause is needed at an enclosure and harmful at a point.

```
CAD_TOLERANCE_EPS=1e-12 cargo test -p geom-brep --lib review_probe::probe_lowest_dense -- --nocapture
eps 1e-12: 199852 dips in the gap asked, 289 read On; by floor(log10 half angle): {-4: (57643, 215), -3: (57488, 74), -2: (57345, 0), -1: (27376, 0)}
python3 review/cone-run/probes/exact_dip.py out/wrong-on-dense-1e-12.txt 1e-12
289 runs read On; 289 have the root and the end within the zero and a point past it, exactly
deepest dip read On: 8.776 eps  (half angle 1.72e-4 rad, slant 334 m; between Stays)
eps 1e-11: 2 read On (deepest 1.79 eps)     eps 1e-10: 0 of 199998     eps 1e-9: 0 of 200000
```

Reach: half angles under 1e-2 rad, 5 to 600 m of slant from the apex,
ε 1e-11 and below. None was found at 1e-2 rad or wider (84,721 dips
asked). A row the fix pass can lift, in `cone_run_rows.rs` (red at
`CAD_TOLERANCE_EPS=1e-12`, green at the default; the four cases are from
the probe's grid, `probe_lowest_decides`, which builds them as below):

```rust
/// **A dip in the band's gap under a needle cone, far from its apex, is
/// neither on nor off**, however the whole line's least rounds.
#[test]
fn a_dip_in_the_gap_under_a_needle_cone_is_not_on() {
    let eps = band().zero();
    for (half_angle, way, slant, s, depth) in [
        (1e-3, 1.0, 600.0, 1e-3, 8.0),
        (1e-3, -1.0, 600.0, 1e-2, 2.0),
        (1e-4, -1.0, 100.0, 1e-3, 2.0),
        (1e-4, -1.0, 600.0, 1e-2, 2.0),
    ] {
        let surface = cone(half_angle);
        let c = beside(half_angle, way, slant, (-depth * eps, s));
        let run = Run {
            root: rises_to(&surface, &c, (0.0, -1.0), 0.0),
            end: rises_to(&surface, &c, (0.0, 1.0), 0.5 * eps),
        };
        let read = run_reading(&surface, &c, run, band());
        assert!(
            matches!(read, RunReading::Uncertified(Some(_))),
            "{half_angle} rad, slant {slant}, {depth}ε deep: {read:?}"
        );
    }
}
```

### MINOR

**m1. `carrier_distance.rs`, `ConeLine::new` and `ConeLine::run`: three
quotients with no pose decided first. Demonstrated. Confidence: sure.**
`crossing = −height/along` is `0/0` for a line lying in the apex's plane,
and `nearest`, `off_axis` divide by the rate across the axis, zero for a
line parallel to it. The NaN reaches `decide` and the run refuses with
`MarginDiag(Invalid)` on `curve_face_end_run_at` or `curve_face_end_run`:
170 of 360,000 fuzzed runs that are within the zero throughout. The
smallest: the cone of 1.3 rad about `z` at the origin, the line through
the apex along `x`, the run of no length `(0, 0)` reads
`Uncertified(Invalid)`, where the same run along a ruling reads `On`
(the unit's own row). In `cross` a line's uncertified run reads as not
joined, so there it is silent. `geom-core`'s README ("Re-posing, never
charging") asks that a divisor that can vanish be a pose decided first;
the doc discloses this for `free` only.

**m2. `line_run_rows.rs`, `a_run_parallel_to_the_axis_reads_its_one_distance`;
`ConvexLine::run`'s cylinder and sphere arms: the new tangent reading's
sign is pinned by no row. Demonstrated (mutants M11, M14 survive).
Confidence: sure.** With the cylinder's `slope` negated, or the sphere's,
all 34 rows of the three files stay green at ε 1e-9 and 1e-12. The row's
note says "Mutant: the tangent's fall not read, red at the last", which
is a weaker mutant than the one that matters. The sphere's `slope` is
not reached at `f64` at all (its `free` is always a number).

**m3. C5's "no answer moves there" is false at `Interval`.
Demonstrated. Confidence: sure.** Of 463,320 transcript rows of
near-parallel lines on a cylinder, base against head, no `f64` row moves
and 4,124 `Interval` rows move from refused to on (497 of them `run_on`
false to true). Every one checked is right: 75,075 on/stays answers at
head against 3,003,000 sampled member lines, no violation. So the
reading is stronger and sound, the claim is wrong, and no row holds the
new answers but the one re-aimed row (m2).

**m4. `docs/predicate-dimension-audit.md` F63, "no verdict rests on the
choice". Demonstrated. Confidence: likely.** Both readings are sound
wherever either is used (0 unsound in 380,000 runs with the split
forced). But whether a run is answered does turn on it: the split reads
the root's own point and the single stretch does not. With a root truly
on the cone, 9 of 120,000 runs at ε 1e-12 read `On` as one stretch and
`Uncertified` as a split (0 at 1e-9 and 1e-6); with a held root that
reads in the gap, as an enclosed one does, the two differ as a rule. No
run was found answered `On` one way and `Off` the other with its root
on. So the row's sentence is too strong, not wrong in kind.

**m5. `end_rule_rows.rs:382`, `a_run_is_on_the_surface_only_where_its_whole_length_is_in_band`.
Read. Confidence: sure.** "On a cone, which has no distance here, no run
is", over `!run_on(&cone, &chord(0.0), ..)`. `chord` is a line, so a
cone now reads it, and the assertion holds because the chord is metres
off the cone. It can no longer go red for what it says.

### NOTE

**n1. The dispatch's "least ε (1.37e-12 m)".** This tree reads
`EPS_MIN = 1.97e-13` at K = 10 and `ADMISSION_FLOOR = 1.78e-12`
(`tolerance.rs`, printed by `probe_dump_arith`). C6 is judged against
both. Confidence: sure.

**n2. A refusal with a name becomes one with none.** `between` on a
steep line whose tangents do not certify answers `Undecided(None)`
(`open.or(from_end.err())` with `from_end` decided). In 30,000 lines, 9
`between` answers went from `Undecided(Some)` at base to
`Undecided(None)` at head, all with the held root off or in the gap;
none in 380,000 runs with the root on. `Between::Undecided`'s doc gives
only the budget and a surface with no distance as the cause of `None`.
Confidence: likely.

**n3. `ends_agree` is handed a cone by no caller.** The three callers
(`topo` `splitting/classify.rs:616`, `boolean/reduce.rs:1352`,
`boolean/factored_crossing.rs:403`) each pass a plane (read). So the new
contradiction on a cone is reached by the unit's row alone, and no sound
body can reach it today. Confidence: likely.

**n4. At `Interval` one point-lifted steep run that is on at `f64`
refuses** (1 of 4,000 in `probe_interval_members`). Not chased.
Confidence: unsure.

**n5. `geom-core` `flagged_census::every_shipped_site_cites_a_ledger_row_that_exists`
is red on base and head alike**, citing `crates/profile/src/path/shape.rs:1052`,
which the unit does not touch. It is in the slow set. Reported, not this
unit's. Confidence: sure.

## Per claim

- **C1 stands (executed).** Formula re-derived by hand and agrees;
  convexity on each side held over 380,000 fuzzed runs (0 sample
  excesses); 0 unsound answers at ε 1e-6, 1e-9, 1e-12, over half angles
  1e-6 to π/2 − 1e-6 and the listed poses. A line parallel to the axis
  or in the apex's plane refuses with a NaN margin (m1). M1 is the one
  wrong "on", and belongs to C6.
- **C2 stands, but for m1 (executed).** The split forced on every run:
  0 unsound. Lines 0, 0.5, 0.9, 1.1, 5, 9, 11, 30 ε aside of the apex,
  runs of no length, ends in the band: answered or refused soundly. A
  line lying exactly in the plane refuses with NaN.
- **C3 partly falsified (executed).** No `On` against `Off`; `On`
  against refused, yes (m4). A named refusal is lost in n2.
- **C4 stands (executed, 1e-9 only).** 4,000 widened cases (root, half
  angle, apex, line, direction, end), about 800 answers, 24 members
  each: 0 violations.
- **C5 falsified as worded, the code stands (executed).** m3, m2.
- **C6 falsified (executed).** Ends and the least point round by at
  most 8.9e-14 m (0.45 ε_min, 0.05 of the floor) over 3,000 rows.
  `lowest` rounds by up to 1.58e-9 m and decides: M1.
- **C7 stands (read; `cross`, `between` executed).** Below.
- **C8 stands (executed).** Below.
- **C9: 13 of 16 mutants red.** Below.
- **C10: two stale sentences** (m5, and `between`'s doc, Style 9).

**C7, caller by caller, for a line on a cone.**
`cross` (`cross.rs:1420`, the end rule): before, `Unread`, so the root's
chord alone; now `On` joins the root to the end, `Off` does not, and
`Uncertified` reads as `Off` on this door. `pose` (`pose.rs:1337`,
`1970`, `reaches`): before unread, now three ways. `Stored::until`
(`store.rs:375`, `between`): before a walk of pieces on `cone_reach`,
now the closed form; in 30,000 lines no `Stays` or `Leaves` changed,
2,073 undecided became `Stays` and 122 `Leaves`. `ends_agree`
(`end_reading`): n3. `topo` `face_reading.rs:193` (`run_on`, a root at
the apex): before always `false`, now `true` for a line within ε of the
cone from the apex to an end, so that end is joined (read only).
`departure` still answers `Unread` on a cone, since it gates on `reach`.
`sweep` calls none of these directly.

**C8.** 30,000 spans at ε 1e-9, base against head (`out/cone-moves.txt`):
`cross` moved on 1,388. 663 refusals became answers; 723 answers became
other answers (an inside root, or no meeting, became a joined end); 2
refusals changed; no answer became a refusal. Every one of the 1,386
moved to a joined end has a span end within the zero. 1,475 joined ends
over 100,588 spans at three ε: every run within the zero by the oracle,
and no inside root was owed to one end alone. Bodies: a block's edge
touching a cone of 0.7 rad in its tangent plane, 216 poses (slopes
0.0175, 0.1, 0.7; near end 0.3, 0.9, 30 ε off; the edge 0, ±0.5, 5, 1e3,
1e6 ε into the cone; both senses) by four operations, 864 Booleans at
ε 1e-9: none builds, and base and head refuse in the same words. No
chamfer, second cone or other ε was tried.

**C9. Mutants planted (16), against the three row files at ε 1e-9 and
1e-12** (`out/mutants.txt`, `probes/mutants.py`). Red: M1 `lowest` never
consulted; M2 the split's sides swapped; M3 `lowest`'s sign; M4 the
too-short clause off; M5 the root's tangent off; M6 the height not
turned to its nappe; M7 unlike nappes read as one stretch; M8 the
slope's climb term dropped; M9 the least point on the wrong side; M10
opposite sides read as monotone; M13 a decided-off least read as the
ends; M15 the split's sides unread; M16 `sin α` dropped from `free`.
Survive: M11 the cylinder's slope negated; M14 the sphere's; M12 the
choice read on the least band (as F63 says it may). The rows changed in
`end_rule_rows.rs` and `line_run_rows.rs` were not mutated for the
defects they were first written for. The implementer's own five mutant
notes were not re-run, but M15 and M7 are two of them and are red where
the notes say.

## Spec deviations

- A divisor that can vanish, read with no pose first (`free`): reported
  in `Stretch::read`'s doc. The same for `along` and `across`: SILENT.
- The choice kept off the log: reported (F63).
- The cylinder's parallel case read by tangents: reported (C5).
- `a_line_touching_a_cone_is_not_read_as_staying_on_it` re-aimed at a
  circle, and the `Interval` parallel row widened from 1e-3 to 0.1 rad:
  SILENT in the item.

## Style

Questions exercised: Q1 to Q8. The three that matter most are marked ★.

1. ★ **Q2, Q5.** `carrier_distance.rs`, `Stretch::read`'s doc (about 30
   lines over 40 of code). It argues that no `f64` answer turns on
   either escape clause, and one does (M1). The long defence stood where
   a row should have. Probably one of several: `ConeLine::run`'s
   "nothing rests on it" is the same shape (m4). Sure.
2. ★ **Q1.** `ConeLine::dist` is a second spelling of the cone's
   elevation beside `height` / `implicit_residual` / `cone_elevation`,
   and `on_side`'s `slope` a second gradient beside
   `implicit_gradient`. The run's ends are read by one and its least
   point by the other, and the 9 differences in m4 are where they round
   apart. The cylinder arm's `from_axis` beside `distance` and
   `wall_approach` is the same class. Likely.
3. ★ **Q4, Q5.** `ConeLine::run` reads a nappe from a point of its own
   (`choose_at` on a height) into `crate::Nappe`, whose doc
   (`offset.rs:112`) says the type exists so that "no consumer re-reads
   the nappe from a point of its own". Either that sentence or this use
   is off. Likely.
4. **Q7.** `Stretch<T, D, S, L>`: four type parameters and three
   closures for three users. `lowest` is `|| None` on two of them, and
   the sphere's `slope` is dead at `f64` (M14). Likely.
5. **Q1.** "Has a distance here" is spelled three ways: `reach(..).is_none()
   && ConvexLine::of(..).is_none()` twice (`reading`, `end_reading`),
   `reach(..).is_none()` alone (`departure`), and `height` being `Some`
   (`off`, `between`). They now disagree on a cone on purpose, by hand.
   Likely.
6. **Q7.** `end_reading` builds a whole `ConeLine` (sines, cross
   products, three quotients) to ask `.is_none()`. Sure.
7. **Q7.** `Side.height` is spelled two ways: `turn(height_at(nearest))`
   for one stretch, `climb·(nearest − crossing)` for a split, which is
   `0·∞` for a level line. Likely.
8. **Q7.** Where the crossing is outside the run the split still reads a
   stretch of no length, labelled with the wrong side. It is harmless
   only because the clamp makes it a point. `(Between::Stays, other) |
   (other, _) => other` took me three reads. Unsure.
9. **Q4.** Stale or loosened prose: `between`'s doc "on a cone with a
   reach of its own (`cone_reach`)" (a line no longer uses it);
   `run_on`'s "(by the surface's `distance` and `reach`)"; the module
   doc lists no cone; `ConvexLine`'s "convex along it" (a cone's is
   convex on each side only, as its own next sentence says). Sure.
10. **Q3.** `HALF_ANGLES = [0.2, 0.7, 1.3]` in every row: the premise
    leaves out the failing case (M1 lives under 1e-2 rad). Sure.
11. **Q3.** `a_run_near_a_rulings_steepness_reads_alike_either_way`
    asserts nothing where the end stands between 0.95 ε and 1.05 Kε; I
    did not count how many of its cases that leaves. Unsure.
12. **Q3.** `a_touch_beside_an_end_on_a_cone_is_the_ends` ends on
    `4·open < all` and `joined > all/3`: counts that a reading getting
    worse can still pass. Unsure.
13. **Q3.** `a_vertex_off_a_cone_contradicts_its_ends_meeting` pins a
    path no caller reaches (n3). Likely.
14. **Q1.** `frame()`, `band()` and a bisection (`rises_to`) are copied
    into `cone_run_rows.rs` from `line_run_rows.rs`; the same frame
    literal is in 12 files. Sure.
15. **Q6.** The item's and the dispatch's counts (167 of 168; 1,300 of
    56,000; 168 pairs; 443 rows; 915 runs) come from scratch probes
    that are not kept, with no register. Nothing computes with them.
    Likely.
16. **Q6.** The conics' follow-up is filed
    (`a-conics-run-on-a-cone-is-read-by-its-chord-alone`, P2), "read in
    the code, not measured": scheduled. Sure.
17. **Q8.** `carrier_distance.rs` is 1,484 lines holding distances,
    runs, `ConvexLine`, `Stretch`, `ConeLine`, walls and departures; the
    header still describes the first two. Unsure.
18. **Q7.** `between_ends` is now a one-line `map_or_else` with five
    parameters, and `walk_within`'s `None` arm is dead from `reading`.
    Unsure.
19. **Q2.** F63's row and `ConeLine::run`'s doc state the same argument
    twice, in two files, kept in step by hand. Unsure.

## Rubric

- **Idiom and structure: 3.** The convex-stretch idea is one clean
  abstraction; it is carried by a four-parameter struct of closures and
  a second copy of the cone's distance.
- **Test quality: 3.** 13 of 16 mutants die, and the apex and steepness
  rows are well aimed; no row under 0.2 rad, the tangent's sign unpinned,
  one assertion that cannot fail for its reason.
- **Doc and comment honesty: 3.** Candid about what is unread and what
  is a choice; one sentence that a measurement falsifies (M1), one too
  strong (m4), four stale.

## Executed, and read

Executed, on a target dir outside the worktree (`Compiling geom-brep`
confirmed), base in a second worktree with its own:

- `geom-brep` fast set at the default ε, head: 3,457 passed, 679 skipped.
- The unit's rows (34 tests in the three files) at 1e-9, 1e-6, 1e-12:
  green.
- `probe_fuzz_f64`: 380,000 runs (20,000 + 6 × 60,000 at three ε), each
  also with the split forced.
- `probe_dump_arith` + `exact_check.py`: 3,000 rows against 50 digits.
- `probe_lowest_decides`: 2,016 dips at each of three ε (8, 0, 0 read
  `On`); `probe_lowest_dense` + `exact_dip.py`: 4 × 200,000.
- `probe_interval_members`: 4,000 cases, 24 members each.
- `probe_parallel_transcript`: 463,320 rows, base and head;
  `probe_parallel_members`: 3,003,000 members.
- `probe_cone_transcript`: 30,000 spans, base and head;
  `probe_cross_joined`: 100,588 spans at three ε.
- 16 mutants × 2 ε.
- `probe_block_edge_beside_a_cone` (`sweep`): 864 Booleans, base and head.
- `geom-core` `flagged_census`: base and head (n5).

Read only: the three `topo` callers of `ends_agree`, `face_reading.rs`'s
`run_on`, `pose.rs`'s three sites, `departure`, the ledger row, the two
work items. Not run: the slow sets, `topo`'s and `sweep`'s own rows,
`Interval` probes at 1e-6 and 1e-12, a dual or a formal scalar, bodies
with a chamfer or a second cone.

The probes are in `review/cone-run/probes/` (`mount.patch` mounts them;
two are mounted by absolute path), and their small outputs in
`review/cone-run/out/`.
