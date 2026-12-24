# Review of PR 10504 at b4c2cdbec1 (merge base 2b8def1d27)

## Verdict: APPROVE-WITH-FIXES
No wrong certificate found, and `f64` is unmoved. Fix MINOR 1 and 2 before merge. MINOR 3 to 5 can go with them.

**The gate has not run on this head.** The PR is a draft: "gate ok" is green, but lint, tests, interval and the slow set all read *skipped*. The evidence is the author's local runs and mine. Of the author's, only the geom-core and topo fast sets, the fixture and three tilted-cut rows were on the head itself.

I saw no other review branch, analysis branch, transcript or new PR comment.

## Findings

**MAJOR**: none.

**MINOR 1. `WithinBand::is_zero` and `rests_on_its_sign` are not `decide`'s at the symbolic scalar, though both docs say so.** `geom-core/src/k_stats.rs`, `predicate.rs` (`zero_within`, `sign_left_open`).
- DEMONSTRATED by a red row, `review_the_symbolic_reading_keeps_decides_zero_and_escalation`: over 486 lengths, 33 differ on zero and 19 on the final flag.
- `w − w + 0.4ε`, w in [0, 2ε]: `decide` reads Zero, `is_zero` says false.
- `w − w + 1.5ε`, w in [0, 0.5ε]: `decide`'s escalation is final, `rests_on_its_sign`'s is not.
- Cause: the symbolic tier reads the expression only where the value's enclosure is undecided. `Against::a_reach` is answered by the value alone, so the expression is never read, and the stored margin is the wide one.
- What it breaks, BY INSPECTION: two edges that `decide` would read as on the ray can be marked a wedge and not a graze. Where the count reaches the mark, the attempt then records an undecided sign that is not open, and a final refusal can read as one to split. The ray is set aside either way, so no answer and no certificate changes. I did not drive a document into it.
- The PR's own row for this uses `Interval` only, where the two agree.

**MINOR 2. "No evidence about K" is false for this door.** `decide_past`'s doc; `zero_arm_usage`'s doc in `tools/k-lint/src/lib.rs`.
- The sentence is `decide_bound`'s, where no choice of K moves the answer. Here K·ε is the only threshold.
- DEMONSTRATED through k-lint: a length at 1.001 K·ε gives `positive`, flagged NearBandAbove and BelowBaselineFloor. At 0.999 K·ε it gives `zero`, no flag and no tally.
- On main the second was `indeterminate`, a rule 1 finding, which ERROR-DESIGN E6 names as what re-opens K. So lengths just short of the threshold leave the K statistics unseen.
- Not flagging the sliver band may be right, since no refusal stands there. The stated reason is wrong, and the lost proximity to K·ε should be said or tallied. There is no k-lint row for the door, where `decide_bound` has one.

**MINOR 3. The change to `represents` has no row.** `ray_crossings` in `solid_contain.rs`.
- DEMONSTRATED by a mutant: with that one reading put back to the old sign reading, all 97 rows run under `solid_contain::` and `side_reader::` in topo's unit tests pass. I did not run it against sweep's or editor-core's suites.
- The new fixture cannot reach it: it is a prism of line edges, and this reading is asked only on a face with an edge not read exactly.

**MINOR 4. Five test docs name mutants that can no longer be written.**
- `Reach::escalated` is gone, but `topo/tests/an_aimed_ray_beside_a_boxed_cylinders_moving_rim.rs` names it twice.
- `.or(Ok(Magnitude::Zero))` on the gap no longer type-checks. It is named in `side_reader_boxed_brick_rows.rs` and twice in `sweep/tests/an_aimed_ray_keeps_its_line_over_a_box.rs`.
- One sibling, in `curved_edges.rs`, was updated, so this is a half-fix. `edge_gap`'s module doc cites these rows as what holds the types' remaining gap.

**MINOR 5. The PR body overstates the third measurement.** It says that with the filters read off the record "it is none". The row says that run dropped the readings outright, stopped at its first moved pin, and is a lower bound. The body carries none of that.

**NOTE 1.** A wedge whose gap lies across ε is refused as one to split, though every member is a wedge or a graze and none answers. It was the same on main. BY INSPECTION.

**NOTE 2.** `fold` now asks the start before the spread, so passages past the band of each other can add an `Advance` escalation where only a verdict stood. I found no answering ray that does. BY INSPECTION.

**NOTE 3.** `a-curved-edge-met-in-band-…` is `open`, but its text says the file it needs belongs to the one-sided lane. If it waits on that lane, it should be `parked` with a blocker.

**NOTE 4.** `decide_past` points at `decide_magnitude`'s precondition (nonnegative by construction), and `fold`'s `hi − lo` is nonnegative only mathematically. It is safe: its upper end is never below zero, so the panic is out of reach. Main did the same.

## Claims
1. **Broken in part.** Past, within and undecided are right at `f64`, `Interval` and symbolic, at both edges, for poisoned and infinite lengths, and for enclosures reaching below zero. A definite negative panics, as documented. The verdict and escalation are right. The probe sample's account of K is not (MINOR 2).
2. **Held**, by reading every reader of the three lengths. `Gap::is_zero` is also read in `fold`, but only to choose the gap that a wedge's mark later reads.
3. **Held.** Rays over boxes with ends on both sides of ε and K·ε, on slab, reflex, needle (wedge), plate and lid bodies, the aim or the height moving:
   - `Interval`, 11 straight bodies, 25,593 boxes at ε 1e-9: 4,635 answered with no escalation, against 1,361 on main. Of seven members of each, none gave another side and none another record of (predicate, sign). A second seed, and both seeds at 1e-6 and 1e-12, gave the same.
   - Curved bodies (5) at `Interval`, 1,250 boxes: 99 answered clean, none parted. Thinner evidence.
   - Straight bodies at the symbolic scalar, 2,750 boxes: 519 clean, none parted.
   - The probe can fail: with a length across K·ε read as within, 2,573 members part from their box's record.
   - A few boxes answer where a member's ray is set aside at a vertex. Each holds an escalation, so cannot certify, and main has the same ones.
   - Two passages of one curved edge I read in the code only. I found no body that gives them either.
4. **Held**, except for MINOR 1. The sign is recorded once, where the count stops. Every caller of `unread` is inside a reader-door attempt that then ends. If an unordered crossing or a corner comes first in the cluster, that one is recorded instead.
5. **Held** by reading, by the author's row, and by the `f64` comparison.
6. **Held.** 693,544 readings (aimed rays, each face's own aim, point containment) over straight and curved bodies, at 0 to 60 ε and within 1e-6 of both band edges, are byte-identical to the merge base at ε 1e-9 and again at 1e-6. Refusal payloads are included. Not run at 1e-12.
7. **Held, with a gap**: MINOR 1's 19 cases read as splittable where `decide` says final. I found none the other way. Refusal wording is unchanged at `f64`.
8. **True and rightly left out**, by reading. P1 fits. I did not re-measure the 96, 356 and 0.

**The shape.** One door is justified: `decide` cannot give this answer and `decide_bound` answers another question. `decide_past` is an adequate name, though it sits near `geom_brep::decide_past_a_zero`. `rests_on_its_sign` can be called twice (`WithinBand` is `Copy`, the method takes `self`, and each call logs) and can be forgotten (nothing forces it). Today one match arm calls it and a row pins that.

## Departures from the rows
- The gap is still asked before the two filters. Said, and filed.
- No cut parameter for ε. Said, and filed.
- The counts file is gone and the acceptance re-read. Said.
- The rider asked for a rim over a leaf compared with its members; the row reads `fold` directly. Said in the closed row and the test, not in the PR body.
- The wedge keeps its sign until the count reaches it. Not in the row; said in the body.

## Ratings
- **Idiom and structure: 4.** One classifier with a closed `Asked`, and `Gap` can no longer be forged from a decision. The copyable logging handle costs a point.
- **Test quality: 3.** The door, `fold`, wedge and driven fixture rows can all go red, but the symbolic claim and `represents` are unpinned.
- **Honesty of docs and comments: 3.** The body corrects its own row openly, but two contract sentences are false (MINOR 1, 2) and five mutant notes are stale.

## What I ran
- Head and merge base built separately at opt 1. My first "base" binary had silently reused head's libraries; I caught it by comparing the two and rebuilt in its own target directory. Every comparison above is from the rebuilt one.
- The `f64` comparison, the box probes, two mutants, the door rows, one k-lint row, `work.py lint` (clean).
- Not run: the author's suites, the driven tilted cuts, the pocket row that is red on main.
- Pushed: `attempts/review-band-<lane>` (<commit>). `review_band_rays` is green, about 14 s for its two rows, so it needs the slow set. `review_band_door` holds the red row of MINOR 1. The dump and the k-lint row are not on it. I did not run clippy on the branch.

## Style
Questions exercised: Q1 to Q8. The ones that matter most are marked (*).

- (*) Q1, `k_stats.rs` `decide_past`, `sure`. Its "what it leaves" paragraph was carried over from `decide_bound`, and one sentence did not survive the move (MINOR 2). `zero_arm_usage`'s doc has the same carry-over. Other prose that pairs the two doors is where I would look next.
- (*) Q4, the five stale mutant notes, `sure`. The class is "Red under &lt;code that no longer exists&gt;". A sweep for `Red under` over the types this PR changed would find any more.
- (*) Q2 and Q7, `k_stats.rs` `rests_on_its_sign`, `likely`. "For a reader that met the length as within, and then found that it cannot answer" is a rule that only the doc states. A getter-like method on a `Copy` value writes to the record.
- Q1, `edge_gap.rs` `Within`, `likely`. `Read(WithinBand)`, `OnCarrier` and `InBand` spell zero-or-sliver twice, once per source. `Mark` follows with `Wedge` beside `SetAside(MarkKind::Wedge, …)`, so one wedge has two spellings, and `unread` has to join them.
- Q7, `edge_gap.rs` `Gap::mark`, `likely`. It filters on `!is_zero()` and then needs an `unreachable!` for `OnCarrier`. The old exhaustive match needed none.
- Q1, `k_stats.rs` `decide_past`, `unsure`. Its panic text is a second, shorter copy of `decide_magnitude_reported`'s.
- Q5, `predicate.rs` `Asked::Reach` and `a_reach`, `unsure`. "Reach" already means `edge_gap::Reach`, an edge's reach and the ray's reach nearby. The door is called "past".
- Q2, `k_stats.rs` `record_escalation` doc, `sure`. The list now runs "; and [`read_in_turn`] …; and [`WithinBand::rests_on_its_sign`]". It is a hand-kept list of who mints, extended by hand again.
- Q8, `k_stats.rs` module doc, `likely`. The doors are listed by hand there, in the gate script and in the dimension audit, and this PR edited all three. The header says the signature is the roster entry, yet the prose lists remain.
- Q3, `a_length_is_past_the_band_alike_at_every_scalar.rs`, `sure`. The name promises every scalar, but the row on the sign's escalation covers `Interval` and one `f64` point. That is the hole MINOR 1 came through.
- Q3, the editor-core fixture, `sure`. A good test: it asserts which aim answered, so it shows the first ray read the edge.
- Q6, the 96, 356 and 0 counts, `likely`. Nothing re-takes them, and the runs behind them stopped at different places, so the table compares unlike totals. The row says they are partial.
- Q8, `solid_contain.rs` `ray_crossings`, `unsure`. The comment "unread is not near" still holds, but `near` now folds past and undecided together silently. The `Reach` it is built from could say which.
