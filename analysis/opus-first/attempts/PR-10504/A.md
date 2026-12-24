# Review of PR 10504 at b4c2cdbec1 (merge base 2b8def1d27)

**Verdict: APPROVE-WITH-FIXES.** No wrong side, no wrong certificate and no f64 change found. The fixes are F1 to F3. No glimpse of another review.
Tests: branch `attempts/review-band-<lane>`. One row there is red at this head on purpose (F1).

## Findings

### MINOR

**F1. `WithinBand::is_zero` and `rests_on_its_sign` do not say what `decide` says, at the symbolic scalar.** `geom-core/src/k_stats.rs:1824,1833`; `predicate.rs:2844,2851`.
- The docs promise "a decided zero, as `decide` would read it" and "the escalation `decide` would have given". `decide_past` stops at the first enclosure short of K·ε, usually the value's own, and `WithinBand` keeps that margin. `decide` goes on to the expression.
- DEMONSTRATED, red row `a_length_within_the_band_has_the_sign_decide_reads`, length `2w − w`:
  - w in 0 to 0.9 ε: `decide` says Zero. `is_zero` is false, and an escalation is logged.
  - w in 2.5 to 5 ε: `decide` escalates as final. Here the escalation is not final.
- Effect: a wedge can be logged as undecided where its gap is a zero, and a leaf that is a final sliver can be bisected. Both are on the safe side, since a wedge refuses the ray either way.
- The author's row on this contract compares at `Interval` and f64 only, so it cannot see it.

**F2. A decision is taken on the reporting margin.** `predicate.rs:2844-2858`.
- `is_zero` picks wedge or graze, and which gap `fold` keeps. It reads `MarginDiag::placement`, whose own doc (2932) says "for composing error text only".
- `sign_left_open` computes `terminal_sliver`, which the driver acts on, from the same margin.
- `scripts/gates/reporting-margin-door.sh` quotes Ev's ruling on PR 3402: "structurally obvious that it's not ok to use this number for anything but error reporting". The gate counts the public door, mints and `terminal_sliver: true` literals, so it cannot see this route.
- F1 is a consequence: the kept margin is a report, not the reading a second question needs. BY INSPECTION. Either decide the sign when it is asked, or take the exception to Ev.

**F3. "Which is no evidence about K" is false for this door.** `k_stats.rs:1862`, copied from `decide_bound`, where it is true.
- `decide_past` cuts at K·ε, so K is what moves the answer. DEMONSTRATED: 5 ε reads past at K = 3 and within at K = 10 and 30.
- An edge gap at 9 ε used to be an `indeterminate` sample, k-lint's rule 1, which ERROR-DESIGN E6 names as re-opening the K question. It is now a `zero` past ε, which no rule flags and the zero tally skips. A gap just above K·ε is still flagged.
- That may be the right choice, but it removes a K signal, and neither the door, `k-lint/src/lib.rs:561` nor the PR body says so.
- k-lint's litmus rows cover `decide_bound` and not `decide_past`.

**F4. The change at `represents` is pinned by no row I ran.** `solid_contain.rs:4226`. DEMONSTRATED by two mutants:
- asking the sign again (the old reading);
- reading a straddle of K·ε as near, which is the unsound direction.

Both survive the 119 rows of `solid_contain`, `side_reader` and `ray_walk`, the new fixture, my boxed discs, and about 4,800 and 4,900 of `topo`'s 5,639 lib rows (the runs timed out). `topo/tests` and `sweep`'s own suites were not run under them. The body claims three lengths; two are pinned.

### NOTE

**F5. Mutant recipes in comments no longer apply.**
- `Reach::escalated` is gone but still named in `topo/tests/an_aimed_ray_beside_a_boxed_cylinders_moving_rim.rs:181,240`.
- `.or(Ok(Magnitude::Zero))` on the gap's decision no longer typechecks but is still given in `side_reader_boxed_brick_rows.rs:357` and `sweep/tests/an_aimed_ray_keeps_its_line_over_a_box.rs:112,160`.
- The PR updated one such comment (`curved_edges.rs`) and left these: a half-fix.

**F6. A count in the filed curved-edge row does not reproduce.** It says 43 rays that read `Out` leave `SpanRead::On` undecided. Over the same eight bodies and three offsets at ε 1e-9 I count 61 of 153, and all 61 also leave `CarrierRead::Clear` ("most", in the row). The finding stands.

**F7. The hosted gate says nothing about this head.** `gate ok` is success, but lint, test, interval, tools and the slow set are all `skipped`. The verification is the author's local runs and mine.

**F8. Three slow-set rows of `topo` are red in my build of the head**, in files the PR does not touch:
- `every_withdrawn_tolerance_stays_withdrawn` and `the_public_surface_door_is_read_only_outside_the_crate`, both with main-red rows under `work/`;
- `a_cone_over_a_bump_meets_it_in_one_loop_about_its_axis`, for which I found no main-red row.

I did not run them on the merge base.

## Claims

1. **Held for the answer; broken for the record's meaning (F3) and for the sign asked later (F1).** Past, within and undecided follow the rule at f64, `Interval`, the dual and the symbolic scalar. Negative margins I read but did not run: -K·ε &lt; m &lt; K·ε reads as within, and a definite negative panics, as `decide_magnitude` does.
2. **Held.** The gap's sign is read in `Gap::mark` (the wedge) and in `fold`'s choice of gap, which only feeds that mark. `represents` and the spread treat the whole band alike. By inspection.
3. **No counterexample, with limits on that evidence.**
   - About 5,760 boxed rays at band scale over 8 bodies (square, L, skew, wedge tip, plates 12 and 30 ε thick, discs of boxed height and radius), plus 1,440 more in which some boxes reach up to 0.3 m. Every ray read whole agrees with its six f64 members; no member read nothing.
   - **These rays have little power**: with a straddling gap read as met, more boxes read whole and none goes wrong, because the ray reads the one side either way.
   - What guards the edge is existing: that mutant turns 4 `topo` rows red (`a_ray_beside_a_moving_silhouette_edge_is_set_aside_at_it` among them) and one of the new fixture's.
   - The two passages of one curved edge were reached only through the `fold` unit row, as the PR says.
4. **Held.** Not logging, logging at the mark, and logging twice each turn `a_wedge_is_on_the_record_only_where_the_ray_stops_on_it` red. `first_count_as` takes the closure by `FnOnce`, so a ray cannot ask twice. The content of what is logged is F1.
5. **Held.** Reading a straddle as one meeting, and asking the spread of one passage, each turn the `fold` row red. Dropping the passages behind the start first changed nothing in claim 6's comparison.
6. **Held.** 252,258 readings at each of ε 1e-9, 1e-6 and 1e-12: 42 bodies (21, and each inverted), aims, rays at 0, ε, K·ε, one ulp and 0.1% either side, and points whose schedule rays pass an edge. Every answer and refusal text is identical to the merge base's. At 1e-9 the only thing to leave the record is `SolidPointRead::Edge`, 382 to 0, always beside an answer.
7. **Held for what I reached.** A straddle of K·ε is never final. The one wrong finality is F1's, on the safe side.
8. **Held.** With the two filters asked first and logged, the fixture goes from one certified leaf to 15, and the rest is refused `Budget(Leaves 32)`. The 96, 356 and 0 I did not re-take; the row says they are partial. The curved-edge row is true, its count is not (F6). P1 for both agrees with the row they block.

**More leaves read whole**, same seed, merge base to head, of 60 rays each: square 6 to 16, L 7 to 19, skew 10 to 21, tip 5 to 10, plate 30 ε 5 to 10, plate 12 ε 1 to 2. Both discs are unchanged (12 and 16), as the curved-edge row predicts.

**The shape of the door.** Not one door too many: the question is different, and its answer type cannot be taken for a sign. `rests_on_its_sign` can be forgotten, and `#[must_use]` would not catch it. A reader that stops without calling it claims to have read nothing undecided. At the one site this is pinned; at a second reader it would be convention.

## Departures from the rows
All stated in the PR body: the gap still asked before the filters, `shown` left alone, no cut parameter on the door, curved edges left out, and a Boolean instead of a bare extrude as the fixture. The first and the curved edges are filed. Not stated: F3's effect on the K signal.

## Ratings
- **Idiom and structure: 4.** One classifier with a closed `Asked`, so no reading is duplicated; F2 is the blemish.
- **Test quality: 4.** Seven of my nine mutants go red, on the row meant for each; F4's two do not, and the sign's contract is checked at the wrong scalars.
- **Honesty of docs and comments: 3.** The PR body is candid about what was not run and what was left out; F1 and F3 are doc claims that are false.

## What I ran
Opt 1, with separate target directories for head and base.
- the f64 dump at head and base, at three ε;
- the boxed fuzz at head, and at base for the first seed;
- nine mutants against `topo`'s ray rows (the filters-first one against `sweep` and the fixture only), six of them against the `editor-core` fixture;
- the fixture unmutated at three ε: green;
- the `geom-core` probes, and `work.py lint`: 0 problems.

Not run: `run-gates.sh`, k-lint's tests, the fast sets, the viewer, Python, the demos.

## Style
Questions exercised: Q1 to Q8.

**Matter most**
- **S1 (Q2, Q5), sure.** `k_stats.rs:1862`: a sentence carried from `decide_bound` to a door where it is false (F3). The same pair is joined in `k-lint/src/lib.rs:561`, whose old text "no K moves the answer" was dropped without a word on why.
- **S2 (Q1), sure.** A wedge now has two spellings: `Mark::Wedge(WithinBand)` and `Mark::SetAside(MarkKind::Wedge, diag)` (`solid_contain.rs:2512-2525`, `edge_gap.rs:60-72`). One is logged when reached, the other already was. The `SetAside` doc has to explain which is which. The filed curved-edge row would remove it, but does not say so.
- **S3 (Q4), sure.** `MarginDiag::placement`'s "for composing error text only" is no longer true (F2). `SizedDecision`'s callers at `predicate.rs:3751,4044` may be the same class; I did not follow them.

**Others**
- **S4 (Q7), likely.** `Within::OnCarrier =&gt; unreachable!` (`edge_gap.rs:68`): the arm is excluded by a `find` two lines up. A gap that yields its open sign, or nothing, would need no such arm.
- **S5 (Q7), likely.** `rests_on_its_sign` reads as a question ("does it rest on its sign?") and is an act that writes the record. At `RayHit::unread` the `.map` over it hides a log write inside a `find_map`.
- **S6 (Q1), likely.** Names: `Placed` is already the name of about a dozen types here, and `WithinBand` is a variant of `PoseRung` and of `part_distance`'s `Whole`, beside `geom-brep`'s module `within_band` and its `WithinBandRead`. Those ask whether a curve lies on a surface, which is another question.
- **S7 (Q1), unsure.** Three words for one thing: the door is `decide_past`, the classifier's variant `Asked::Reach` (`a_reach`), the ray's type `Reach`. In `solid_contain`, "reach" is also a root's reach (`reaches_root_in_band`) and the ray's window.
- **S8 (Q3), likely.** In `only_a_length_across_the_bands_edge_is_undecided`, the `rule` function restates the implementation's comparison. The hand-picked ends carry the test. It holds no negative margin, though the classifier's arm has a negative half.
- **S9 (Q2), unsure.** `fold`'s doc comment narrates the order of its branches, and that order is now part of the contract (start, spread, straddle, gaps). It is a long sentence to keep in step by hand.
- **S10 (Q6), sure.** `edge_gap::shown` still reads a margin from 2 ε to 20 ε as unplaced, though no member shows it. Disclosed and filed, but inside the filters' row and not in its title, so a search for `shown` by title misses it.
- **S11 (Q8), likely.** `edge_meets` keeps two `reader_door` markers whose text names an older row, `the-foots-gap-the-solid-rays-…`, while this PR files the row that will remove them.
