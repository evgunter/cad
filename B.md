Review of PR 10373 at 0151a58394: APPROVE-WITH-FIXES. The one MAJOR must be fixed before merge: `Beside::Ends` loses or refuses true meetings.

I read no other review of this PR, and pushed and posted nothing. All probes ran the base's line arm and the new one in the same binary. "z" is the band's zero, and K·z its escalation.

# Claims

**1. Each answer is sound: held at K = 10 and 2.5, broken below about K = 2.**
- Run, crossing, apart and the fall-through hold by derivation. A crossing pose only offers a candidate, which is then read on both spans, so skew lines or a root outside the overlap cannot make a false meeting.
- `held_off` is sound. The offset's part along any fixed unit direction bounds its length from below. A zero sum gives NaN at `f64`, which reads as "no".
- 56,660 random poses at K = 1.2, 1.5, 2.5 and 10, `f64` and `Interval`, compared with an `f64` segment distance. The "ends" answer fails, see 2.
- My "false meeting" count is not evidence against the arm. The examples I read were answered the same by the old arm: a point just past z that the end rule accepts, or my own distance skipping a very shallow crossing.

**2. The facing ends were read before the pose: BROKEN.** See MAJOR 1. Joined ends do reach the reading (read, not probed).

**3. An overlap whose length is in the gap: held, with a note.** For lines of small slope, overlaps of 1.1z to 9.9z all refuse and 10.1z is a run. For a very short span crossed at slope 0.15, 9.9z is a definite end meeting and 10.02z a definite run (NOTE 1).

**4. An offset in the gap, with the tilt deciding a crossing: held.** A 1 cm edge rising 1.01z to 9.9z refused at every ratio from 1 to 10⁴, in both orders, because its own end is in the gap. No definite wrong answer was found.

**5. No consumer needs more from a run: held by reading.** The answer now holds one witness where it also held the ends. Each reader I followed gets the ends itself (`arc_interiors_meet`, step-import `landings`, the vertex readings in `curve_face`). The middle can be 5z from an end, so a later place reading there refuses, loudly.

**6. Operand order gives at most a refusal: held at K = 10 and 2.5, BROKEN at K = 1.2 and 1.5.** See MINOR 2.

**7. The table of readers: held, one omission.** `topo` `boolean/reduce.rs` `boundary_meets_circle_only_at` reads `BoundaryReading::shared`. It sweeps a circle, so it never reaches this arm.

**8. Bodies: held in what I tried.**
- 2,520 operations: five tool profiles (triangles, a square notch, a pentagon), at a block's edge inside it, from its corner and overhanging it, rises 0.5z to 12z, three operations in both orders.
- No body that built was lost and no volume was wrong. 4 that refused now build with the right volume and pass tier 3; the census leaves all 4 undecided (`CensusUndecidable`). 6 bodies the census escalated on now pass it. 5 refusals changed their reason.
- 2,263 of the 2,520 refused on both arms, so this is thin evidence about building.
- I find the 70 undecided acceptable: they are loud and I saw no fault behind them.

**9. The rows go red where they say: held for the main arms, with gaps.** See MINOR 3. The changed expectations in `meet_rows.rs` and `parallel_margin_rows.rs` follow from the rule: `E + 2·rate·e` is the pad's own threshold.

**10. The line and conic arm reads as before: held by reading, not run.** The decisions and their order are the same. The pad's sum is now associated differently (`l/2 + (noise + 2e)`), so a margin can move by an ulp. "Exactly" is true of the logic and not of the bits.

# MAJOR

**1. `Beside::Ends` drops the crossing on a premise that is false for skew lines** (`pose.rs:1933-1936`, module docs `:84-86`). Demonstrated.
- The premise is that a meeting lies within z of both facing ends. When the projections overlap by up to z, the meeting can lie up to 2z along the line from the first span's end, and that end up to √2·z from the other span. The other span's facing end can be anywhere: in my pose it is half a metre away.
- Pose: a = (0,0,0)–(1,0,0); b perpendicular to it, half a metre each way, crossing at 0.9z inside a's end and 0.9z above it. The spans are 0.9z apart.
- **K = 1.2: `meet(a, b)` answers no meeting, silently**, at `f64` and `Interval`. The old arm answered (Stop, On). `admissible` takes any K above 1, and `CAD_AMBIGUITY_K` sets it. The ratified floor above 2 (`ks-admitted-floor-rises-above-2`) would close the silent case, but it is not in the code.
- **K = 10: the same pose, which the old arm answered rightly, now refuses.** So do the poses at 0.2z/0.99z and −0.5z/0.9z, and those at 30° and 60°. The other operand order refused already.
- The random poses found both: 2 silent misses at K = 1.2, and 55 answers turned to refusals at K = 10.
- Offering the crossing there as well removed every silent miss, and every such refusal at K = 10 and 2.5, in a second random run. It passed all 428 curve-pair and curve-face rows I ran. So no row pins this loss. Check that cure's conditioning on nearly parallel lines, where the root is poorly placed.

# MINOR

**1. A refusal that is on no log** (`pose.rs:1807`, `:1942`). Demonstrated. `beside` drops its record for every `Open`, also where the pair then escalates by the reading held in it.
- A line lifted 0.9z that drifts 0.8z over a metre: `pose` refuses by `Offset` with 0 escalations logged; the old arm logged 2. A line rising 5z refuses by `Offset` while the log holds only `Tilt`.
- `k_stats::splice_superseded`'s docs say the subdivision driver would read such a node as decided. In `meet` the ends' own readings usually put another escalation on the log, which hides it.

**2. Below about K = 2 a "run" can be a steep crossing** (`pose.rs:1915-1918`). Demonstrated. The comment says that the cosine is near one; the bound is only sin ≤ 2/K.
- At K = 1.2, lines crossing at 54° read as a run in one order and as an interior crossing in the other.
- At K = 1.5, a run in one order and an end meeting in the other.
- Two poses that read as a crossing now refuse with "one curve whose two runs read square to each other".
- The K floor would close most of this. Until then, say so or link its row.

**3. Behaviour that no row pins.** Seven of 19 mutants survived the 428 rows (`order_rows` included, `rev_`/fuzz rows not; topo's rows not run on mutants):
- the overlap's rounding charge dropped;
- the held gap reading dropped, so the pair refuses by another reason;
- `Coincident` never answered where projections meet end to end;
- the run's margin taken from one end only;
- the record never spliced;
- **the run's middle put at the overlap's end**, although "inside both spans" is what `closed` relies on without reading it again;
- the crossing offered at `Ends` (MAJOR 1's cure).

**4. A stale doc on the short overlap** (`curve_pair.rs:1113`). Read. `finish` says that an overlap on one curve is a run from about twice the escalation. For lines it is now one from just past the escalation, as the new row pins.

# NOTE

1. A 9.9z span is a definite end meeting and a 10.02z one a definite run, with no refusal between them in one order. C5's short-overlap rule allows it, but it is a jump worth one sentence. Demonstrated.
2. `parallel_margin_rows.rs`: between the two thresholds, where the tilt drifts by more than E, the row asserts nothing. Its doc does not say that this range is left open. Read.
3. The hosted "gate ok" at this head is green with every other job skipped, so it is no evidence. The body does say that CI has not run.

# Ratings

- **Idiom and structure: 3.** The screens split cleanly, but the pair's answer is spread over five readings and a five-armed match.
- **Test quality: 4.** An exact-rational oracle and rows that go red on most arms; the witness's place and the skew end case are unpinned.
- **Honesty of docs and comments: 3.** The PR body is unusually candid, but two comments state premises that are false (`:1933`, `:1915`).

# Deviations from the ruling

**Disclosed:** a gap length goes on to the tilt; a gap offset yields to a definite crossing; readers got no new way to ask for one curve over both spans; the conic arms are left and filed.
**Not disclosed:** end-to-end skew pairs that used to answer now refuse; the refusal that is on no log; what a run means at low K.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for `pose.rs` and `curve_pair.rs`.

- **[matters most] Q2/Q4, sure.** `pose.rs:1933` and `:84` carry the whole safety of `Ends` in a sentence that nothing checks, and it is wrong. `:1915` and `:72` ("inside both spans by half a length that was decided") are of the same class: half of a decided length is itself in the gap. I would look at every "so it is not read again" in this module.
- **[matters most] Q7, sure.** The detach-and-splice in `beside` is all or nothing, while its answer has three fates: it stands, it is superseded, or it is held and then refused by. `OpenDistance` in `curve_pair.rs` already models that with `stands` and `passed`. Carrying the record beside the held reading would have made MINOR 1 hard to write.
- **Q1, likely.** `beside`, `one_line` and `route`'s level offset each ask whether two lines are within the zero, over the overlap, over both spans, and at the middle. They are three extents of one reading, kept as three functions with their own refusal rules.
- **Q1, likely.** `Pose::Run` and `Pose::Coincident` are distinct at the pose and merge into one `shared: Some` in `Meetings`. The doc now explains in prose which claim a reader has. The type says less than the pose knew.
- **Q1, unsure.** Two identical collinear lines are now `Run`, and `Coincident` for lines is left for short or end-to-end overlaps. The name no longer suggests when a line pair gets it.
- **Q7, likely.** After `screened`, `route` never returns `Apart` or `Parallel`, yet `line_line` still matches both (`:1945` and the arm above it). `Screen::Clear(_)` also takes any route as parallel. A narrower type for each half would remove the dead arms.
- **Q5, unsure.** The "Two lines" module doc is now a decision procedure in prose beside the code that makes it, and it is where both false premises live.
- **Q3, likely.** The seeded row's random poses did not reach the skew end case, and it runs at K = 10 only, so "no answer is false" is pinned for one K.
- **Q6, likely.** The two disclosed choices are improvements and need no follow-up. The conic arms' gap is filed.
