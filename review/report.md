# Held spans (`5016b6549a..88f382aae0c`): review

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 2 MINOR, 5 NOTE.

No answer moved in anything I ran, and the saving is real. The record of decisions does
move, for a segment whose lowering is left undecided, and a public door reaches that.
And no test goes red when the spans are lowered before the joint pass has changed the
segments.

An outage stopped the work between 27 December and 2 January. It cut short one run, the
`Sym` dump in a debug build, which was replaced by a smaller one in release. No finding
rests on a run that it cut.

Lines are those of `88f382aae0c`. "Base" is `5016b6549a`'s own `crates/profile/src`
with only the dump added, built with the same settings.

## Findings

### MINOR 1: a pair that refuses for an undecided lowering no longer carries it (claim 2). DEMONSTRATED

`crates/profile/src/meeting.rs:159` (`Regions::of`), `:232` (`Regions::spans`).

The base lowered the segment again inside the pair's question, so an undecided reading of
an ellipse arc's frame was that question's own. Now it is read once, outside, and
`Regions::spans` hands the pair the refusal alone. The question's frame catches nothing,
so the pair is recorded as left open *with no margin*.

Input, all through public doors, in a `Sym<Interval>` session: `ellipse((0, 0),
(cos t, sin t), 1, 0.6)` with `t` a parameter over `[0, 2]`, beside `ellipse((0.5, 0),
(1, 0), 5, 4)`, by `ConstructedProfile::validate`. Also at `[0, 3.2]` and `[0, 7]`.
The error is the same on both trees: `MeetingUnread`, `Span(Ellipse(Frame(.. Escalated
..)))`. The record is not:

| | base | the change |
|---|---|---|
| the pair's name | `Named(Undecided, [0, 1])` | `Named(Unread, [0, 1])` |
| escalations | `EllipseFrame::Basis`, `Gate::SegmentsMeet` | `EllipseFrame::Basis` |
| verdicts | | `DoorRead::Unanswered` added |

`CandidateRead::Undecided` is "a margin in band says so on the record", and `Unanswered`
is for a question that left no escalation. Both now say the wrong thing of this pair.
`k_stats::leave_once` states the rule that is broken: what a held reading left undecided
is every asker's.

*What it costs today*: I found no changed outcome. By reading, `classify_replay`
(`crates/editor-core/src/drive.rs:2260`) goes by the first escalation, which is `Basis`
in both, so a leaf is split alike. Not run.

The same happens in 24 of 48 in-crate cases, a full turn beside a square, at `Interval`
and `Sym<Interval>`, each loop first (`c4_dump::dump_wide_full_turn`).

### MINOR 2: no test holds the spans to the segments as the joint pass left them (claims 3, 6). DEMONSTRATED

`crates/profile/src/validate.rs:2198`.

`round_legs` changes `loop_segs` in place (a nearly round ellipse arc becomes a circle's)
and `Regions::of` has to come after it. The code is right. A mutant that builds `Regions`
before the joint pass stays green in all 1,076 tests of the per-PR set and in the 25
slow ones of `tests/all.rs`. It is not equivalent. In each of 6
sketches with a whole ellipse of semi-axes `1` and `1 + 1e-10` or `1 + 4e-10`, which the
pass makes a circle, another ellipse and a square, four answers to `Gate::SegmentsMeet`
drop off the record and three readings of a frame come onto it (`c4_dump::dump_rounded`).
No answer changed in those. The order mattered at the base too. Now the
spans that are read depend on it as well as the boxes, and no comment there says so.

### NOTE 1: the refusal is not the kernel fault that its doc says. DEMONSTRATED, older than this change

`meeting.rs:27-31`: `PairUnread::Span` is "a kernel fault", since the segment's checks
leave "no range of its direction that wide". MINOR 1's input is such a range. A full
turn's checks read no direction. `is_defect` then tells the author of a good sketch that
the kernel is at fault.

### NOTE 2: a pair of `Regions::spans` can be asked that it does not hold. BY-INSPECTION

`meeting.rs:232`: with no ellipse arc in the profile `Regions` is empty and `spans`
panics on its index. The doc says "a pair that comes to the planar reader" and not that
it panics. No caller does this today: `meeting` asks only past `Closed::of`, the same
question that `Regions::of` asked.

### NOTE 3: a smaller sketch than the row's keeps a large factor. DEMONSTRATED

The row says so of a small one. At 24 sides, every third an arc, the held pass is 4.9
times `seg` at a `Sym` point, and 7.7 to 9.6 over a box. At nine lines it is 12 at a
point and 19 to 23 over a box. "Four times over a box" is for sixty lines alone.

### NOTE 4: a held span altered to claim less of its ends passes every test. DEMONSTRATED

With `landing_within([9, 9])` on each held span, the per-PR set and the slow tests of
`tests/all.rs` stay green. It is the safe direction, which can only refuse more, and the figure
is not this change's.

### NOTE 5: the change adds no test. BY-INSPECTION

What catches a wrong span are older rows. None says that a held span is what the segment
lowers to, which is the change's whole claim. `c4_time::c4_pairs` is one way to say it,
in some seconds.

## The claims

1. **No answer moves: held, in what was run.** Whole validations, both trees, two orders
   of the segments and of the loops, answer and record as text: 2,944 passes at `f64` and
   1,114 at `Interval` (points, and boxes of 1e-10 and 1e-6) are byte for byte the same.
   At `Sym<Interval>`, 35 are (points, and sizes known to a thousandth). That run was
   stopped there, for memory. Pair by pair, past the first refusal, held against freshly
   lowered: 9,420 reads at `f64` and 1,908 at `Interval`, both ways round, 5,630 of
   them across two loops, no difference. The same at `Sym` was
   killed after one sketch at a point, I think for memory.
2. **The record does not move: broken** for a lowering left undecided (MINOR 1). Held for
   a segment in several pairs that are read (the dumps above, 544 guided passes at `f64`, 154 at
   `Interval` and 4 at `Sym`). A reading left undecided always refuses the lowering (by
   reading `Curve3::conic_frame`), so there is no span that rests on one. A refusal with
   no margin (`Radius`, `SemiAxis`, `NoTurn`) was only read: a segment's own checks come first.
3. **Never stale: held, by reading.** `Regions` is a local of `validate_loops`, built after
   the last write to `loop_segs` and dropped with the pass, with one band, session and
   scalar. The type does not enforce it, and no test does (MINOR 2).
4. **Nothing new lowered or refused: held, by reading.** The base's `Regions::of` already
   lowered every segment of a profile with an ellipse arc, for its box. One with none is
   still not lowered. A refusal is raised only where a pair asks, as before.
5. **The table: held.** My run, release with debug assertions, other builds on the
   machine, µs for the pass, every pair sent to the reader:

   | | `seg` | for each pair | held |
   |---|---|---|---|
   | sixty lines, `Sym` box (the row: 5,158, 28,156, 21,121) | 4,574 | 29,172 | 22,524 |
   | the same, turned (5,252, 39,295, 20,777) | 4,915 | 45,510 | 20,110 |
   | mine: 24 sides, every third an arc, `Sym` point | 1,270 | 9,096 | 6,171 |
   | mine, `Sym` box | 1,429 | 15,982 | 13,732 |
   | mine, `Sym` box, turned | 1,952 | 23,085 | 14,940 |
   | mine, `Interval` point | 216 | 640 | 611 |
   | mine, `f64` | 47 | 116 | 113 |

   With an ellipse arc for every third side, which is what ships today, a `Sym` point goes from
   15.1 s to 11.5 s. I did not check the row's figures for the suite, for a guided
   `validate`, for memory, or the corner row's table.
6. **The tests can go red: held but for one.** Red tests of the per-PR set, 1,076 in all:

   | mutant | in `src/` | in `tests/` |
   |---|---|---|
   | 1: the two spans swapped | 2 | 35 |
   | 2: the next segment's span | 2 | 48 |
   | 3: the first segment's loop for both | 1 | 7 |
   | 5: each held span endless | 2 | 55 |
   | 6: always segment 0 of the second's loop | 2 | 47 |
   | 8: the first segment's span twice | 2 | 54 |
   | 7: spans lowered before the joint pass | **0** | **0** |
   | 4: each end said to stand nine zeros off | **0** | **0** |

## Style

Exercised: Q1 to Q8. The two that matter most are marked.

- **(main) The pair is named twice at each call, and nothing ties the two.**
  `validate.rs:2205`, `:2219`: `judge_held(&loop_segs, pair, || regions.spans(pair), band)`.
  The function takes the segments and, apart, a closure that must give the same two
  segments' spans. Every mutant above that swaps one typechecks. The line is also
  written out twice. Likely.
- **(main) A second way to lower a pair, for tests alone.** `meeting::spans`
  (`meeting.rs:124`) and `judge_pair` (`validate.rs:2804`) are `cfg(test)`, and the rows and
  fuzz of the pair's question now run on them, while what ships is `Regions::spans`. Only
  rows that validate a whole sketch reach that. Sure.
- **Half-swept rename.** The README's `judge_pair` became `judge_held`. Still naming the one that
  is now for tests alone, as the pass's reader: `seg.rs:4449`, `seg_reach_fuzz.rs:749`,
  `pair_question_fuzz.rs:3`, `tests/scalar_channels_probe.rs:100`,
  `docs/predicate-dimension-audit.md:910`, and open rows under `work/profile/` and
  `work/ovoid/`. Sure.
- **`Regions` is no longer what it holds.** It is now a profile's spans, with a box
  beside each, and `Place::span` is a pair of both. `regions.spans(pair)` reads
  oddly for it. Likely.
- **The doc says what the record holds and not what it lost.** `meeting.rs:141` says that
  the frame's readings are on the record "whichever pairs are read and whatever they
  answer". It does not say what a pair that rests on one left undecided then records,
  which is MINOR 1. Likely.
- **"The spans of two segments that no profile holds"** (`meeting.rs:122`) can be read as
  "that no profile has a span for". Unsure.
- **The row's two tables are of two states.** The one at stored points is "before each span
  was held", the other is before and after, so the closing sentence's "1.1 to 2.2 times"
  is of code that is not what lands. It is also of one day on one machine, with nothing
  that takes it again and no reason given why not. Likely.
- **Three rows in `seg.rs` (5331, 5357, 5381)** each import `spans` and spell the pair
  twice, for a parameter that has one value in a test. Unsure.

## Run, and not run

- `cargo nextest run --profile ci -p profile` at the change with my probes in it, no mutant
  on: 1,079 passed, 3 of them my own. One more of mine, the `Sym` dump, was still
  running at the outage. 40 of the crate's tests are off that profile. Of those, the
  `tests/` ones ran with mutants 4 and 7 on.
- `python3 scripts/work.py lint` passes.
- Probes: `crates/profile/src/c4_dump.rs` (the dumps), `c4_time.rs` (the timing, and the
  pair by pair comparison), a door at the end of `validate.rs`, and the mutants in
  `meeting.rs` and `validate.rs`, by `$C4_MUTANT`. `review/build-both.sh` builds both trees.
- Not run: clippy, fmt, `topo`, `sweep` or `editor-core`, the `probe` feature, `Dual`, the slow
  tests in `src/` with a mutant on, and a guided pass over a `Sym` box.
