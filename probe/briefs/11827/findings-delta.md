# Delta review of PR 11827 at 9955a9d780e

**Verdict: NOT-MERGEABLE-AS-IS**, for finding 1 alone, which looks like a small fix. The rest of the rewrite holds and is clearly better than main. "Main" is 7db57b43af5. 0 means none seen in the draws.

## Claims
1. **Cured: findings 1, 2, 4 and 6.** Seed 5, draw 796 now answers a run on the whole box. The K 2.1 row goes red without the ask, and boxes at K 2.05, 2.1 and 2.2 gave 0 false "no run". **Finding 5 not recounted** against main at pose level.
2. **Holds, but for kinds already filed.**
   - `Interval`, 120,000 pairs in both orders: false box answers 1,252 → 0, and parted records 14,253 → 1,626. Of those, 1,552 are the row's kind. The other 74 are end readings (`MeetRead::Same`, `EndRunRead`), as on main (94).
   - **A box answers over a refused member** at 116 readings (main 565). The pose cases are `a-crossing-that-a-box-answers-is-refused-at-its-member-between-level-and-tilted`. I saw no false answer among them.
   - **The six readings the other way: probably rounding; not reproduced.** In two `Sym<Interval>` seeds I met none. By paper, a 6e-9 m edge at 20 m has its direction rounded by about 6e-7, which moves the other edge's ends by more than ε once that edge is longer than about 2 mm. A `Sym` box keeps the ends exact, and an `f64` member does not.
3. **Holds, by reading and draws.** `Ends` over `Crosses` leaves out only a crossing beside ends that are read. `One` is read the same along both lines. With `rank` turned about for everything but `Run`, **no row and no draw hears it** (4,200 pair orders, `f64` and boxes).
4. **Broken in three ways, none a wrong run.**
   - Finding 1 parts the orders at the crossing.
   - At `f64`, one order refuses at 4,584 of 1,080,000 readings (main 29,358). In the pairs I split out, the pose was the same in both orders, so the cause is after it.
   - Lists of meetings name different ends at 1,610 readings (main 951). More pairs answer now, so the counts do not compare directly.
   - Orders that disagree on a run: 2,476 → 0.
5. **Broken: finding 1.** No meeting is lost: 0 with exact distance under 0.999 ε in 180,000 pairs. `ByItsGap` saying "no meeting" is right wherever I looked: past the band, the two edges come closest at an end, and each end is its own candidate.
6. **Holds, by a mutant and by reading.** Asked after the refusals instead, it changed only which refusal is given, never an answer (K 10 and 2.1). In 8 of 8,400 boxes the refusal became final.
7. **Mostly holds.** Seven of nine mutants go red, on the rows that name them. Two do not: findings 2 and 3.

## MAJOR
**1. The crossing's two points no longer go together on shallow lines. DEMONSTRATED, sure.** `pose.rs`, `line_line`'s `crossing` (`tb: lb.param(other)`), with `curve_pair.rs` `lines_gap` and `read_placed`.
- **Cause:** each point is placed by its own division by the sine squared, so each carries its own rounding over the sine. `lines_gap` then measures a point to the other *line*, which cannot see that the two places are far apart. Main used one point for both.
- **Places apart:** an exact oracle (rational arithmetic in Python, on the stored ends) judged 60,000 shallow pairs per ε, in both orders. Interior crossings whose two places stand more than 1.01 ε apart:

| ε | main | head |
|---|---|---|
| 1.37e-12 | 0 | 142 |
| 1e-9 | 0 | 2 |
| 1e-6 | 0 | 0 |

- In another seed they stood 7.4 ε apart at ε 1e-9 (sine 3.3e-8, metre-long edges), and about 6e5 ε (0.6 µm) at 1.37e-12.
- **A false meeting:** at ε 1.37e-12 the head reports a meeting of two edges that are exactly **7.05 ε** apart, and in another seed 2.78 ε. The swapped order refuses both, and main refuses both in both orders. The second edge's rounded place reads inside, though the true crossing is past its end.
- **An order parts at ε 1e-9 too:** two edges of 15 mm and 7.3 m, sine 1.8e-9, answered in one order only.
- **Consequence, by inspection, likely:** `census.rs` `cuts_of` cuts each edge at its own parameter, so one meeting becomes two cuts apart. `read_placed`'s doc says that the gap between the two places is what a meeting reports, which is no longer so.
- **A pointer:** with `tb` taken from the first point again, the oracle found 0 such pairs and 0 order differences, and one row goes red (`a_boxed_crossing_is_read_at_each_lines_own_point_and_by_either_gap`). So the second point earns its keep over boxes, and costs at `f64`.
- Pairs to pin (`f64` ends a0, a1, b0, b1):
  - 7.05 ε, at ε 1.37e-12: `[-6.767672340629273e-12, 2.4522735619860042e-12, 3.100996473971356e-12], [-0.5143506778448352, 0.18637553731674733, 0.23567920521301483], [0.07641618330037088, -0.02768948858672608, -0.03501444855114649], [1.5687285274940437e-12, -5.68430518009228e-13, -7.18802771145329e-13]`
  - 7.4 ε, at ε 1e-9: `[3.4523876359537917, -2.9520104299561734, 0.6819922298759276], [-1.0407359775021132, 0.7840296992233118, 0.9236617270439176], [-0.05562239966064782, -0.035093944176199515, 0.8706758864613051], [-1.1526126896049222, 0.8770553451308941, 0.9296792036751996]`

## MINOR
**2. No row holds `run_left_open` being asked ahead of a refusal. DEMONSTRATED, sure (one run).** Asked only once a line has answered, every row stays green, `a_run_left_open_leaves_no_final_reading_beside_it` among them, though its doc claims just this. The fault shows in about 1 box in 1,000, so it needs a pinned pair.

## NOTE
**3. The order of `rank` below `Run` is unheard (claim 3).** Either a pair shows why `One` and `Apart` speak first, or "either answer will do" is the simpler thing to say.
**4. Meetings at an end can stand a little past ε.** Up to 1.54 ε on both builds. The head answers some of these where main refused, by the end's snap.

## Style
Exercised: Q1, Q2, Q3, Q4, Q7. **Most important: S1.**
- **S1 (Q4, sure).** `lines_gap`'s doc says that the two points may lie "far larger than the band" apart, and treats that as harmless. `Meeting`'s doc tells a reader who wants a point of one curve to ask at its own parameter. The two cannot both stand.
- **S2 (Q1, likely).** "A line that answers speaks for the pair" is said four times: the module docs, `either`, `lie`, and `why` in `line_line`. The offset's affine argument is said three times. One of each would do.
- **S3 (Q1, likely).** `Stand` (7 cases), `Lies` (3) and `Pose` say one thing at three sizes, and `line_line` ends in an `unreachable!` for pairs the types allow.
- **S4 (Q7, likely).** `lie` promotes `One` to `Run` with two more decisions, beside `runs_along`, which reads the same length. A run is now shown in three places.
- **S5 (Q7, sure).** The end of `line_line` is far easier to follow than before. `stand` and `beside` read well.

## Rubric
Structure 4, tests 3, honesty 5.

## Not looked at
`topo`, `editor-core`, any driven document, clippy, the gates; finding 5's count; the merges of main. Main's `Seat` and `read_end` I only read, and saw no conflict. In `curve_pair`, 734 rows pass and the known `two_arc_held_ellipses_through_one_point_meet` fails.

The hunts, the oracle's draw and the mutants are uncommitted in /home/user/rv-11827 (`curve_pair/rv_hunt.rs`, and the edits to `pose.rs` and `curve_pair.rs`). I removed my build directory and the main worktree, as the disk was at 89%.

# Decisions of the orchestrator (2026-12-27, 17:01Z)

Verdict taken: finding 1 blocks, and is cured in this PR. No second round of the whole unit: the
same reviewer agent reads the fix's delta with its own oracle.

1. **Finding 1 TAKEN**, by the implementer's form: a reading takes ONE point and its foot on the other
   line, so the two places are one place on two lines; the pair from the other line's point is read
   only where the first leaves something open, and an answer of either speaks for the pair. Conditions:
   - at `f64`, by the oracle, 0 crossings whose places stand over 1.01 ε apart, at the three ε, and 0
     false meetings; both pinned pairs in both orders are rows;
   - the two orders name the same meetings or both refuse, with the fallback in (the oracle's 60,000);
     where they name them, their places agree within the band's zero;
   - the pinned boxed row keeps its answer as it is worded. If it cannot, back to the orchestrator;
   - box against members on the new form: false box answers stay 0.
2. **Finding 2 TAKEN**: a pinned pair, red when the run left open is asked behind the refusals.
3. **Finding 3 TAKEN as text**: either answer will do, said once.
4. **Finding 4**: a count, no code: how many of these the head answers where main refused, the largest
   distance, and by which reading. If it is the end's own rule (an end owns what is joined to it, C5),
   one sentence in the body; if it is a second place that parts as in finding 1, it is finding 1.
5. **S1 TAKEN with finding 1, S2 TAKEN, S3 and S4 left out** (a row, P3 E, if the author thinks them
   worth doing; else nothing).
6. **Runs after the fix**: the hosted fast set of the four crates at three ε, `curve_pair`'s and the
   census's slow rows by name, `corpus_finish_count`. The corpus comparison is not run whole again.
