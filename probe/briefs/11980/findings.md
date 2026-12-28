# PR 11980, review at afcd64b2af1: decisions of the orchestrator

APPROVE-WITH-FIXES, 0 MAJOR, 4 MINOR, 5 NOTE. The report is below, whole.

| Finding | Decision |
|---|---|
| MINOR 1, the slack off the lift alone survives | TAKEN: the reviewer's row 6ca3af2d412, seen red under its mutant on the final head |
| MINOR 2, `conic-bend-side-reads-no-slack` | TAKEN: closed here if a row holds the conic flank tied with a held plane; write that row if it is short, else the tracker row stays open for it alone. `work/honeone/plan.md` too |
| MINOR 3, the fuzz's dead arm | TAKEN: `wrong`, and its doc |
| MINOR 4, `Hidden`'s doc | TAKEN: "is shown to", and why this bound is an answer where the charge's is an escalation. The ground is that main answers the same in that window, and that a better height would move an answer; so a line in the row that has the two homes says what a tighter height would give (the ellipse 5000 by 1500) |
| NOTE 1, the audit line | TAKEN |
| NOTE 2, the body's counts | TAKEN: 555 of 2,364, with the range, and that no answer changes |
| NOTE 3, seven closed boxes whose members part | TAKEN as one row in `work/leafrecord/`, at the priority of `four-drawn-booleans-...`, each seed with its first divergence and the reader's name; a search of `work/` for the other names first |
| NOTE 4, NOTE 5 | NOTE 4 one line in the body. NOTE 5 nothing, unless no row says that the operands do not build at plain `Interval` |
| Style, one early branch for a tie that is not the band's; a plainer `match`; the module header; two things called `Hidden` | TAKEN: one of the two is renamed |
| Style, "slack off, then the band" in two homes that record it differently | A row in `work/leafrecord/`, P2, with `witnessed` and the jet's `settle_as` as the next places to look |
| Style, `slack: Option<T>` | TAKEN if it falls out of the early branch, else left |

Also owed: `pr: 11980`, seeds 1860 and 6605 cured in the row, seed 9's line, main merged in. The reviewer's 38 boxes go into the body: closed and parted on main, equal to every member here.

After the fixes: my read. No delta review, unless the answer of a reading changes.

---

# Review of PR 11980 at afcd64b2af1 (FULL, sole reviewer)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR, 4 MINOR, 5 NOTE. I found no wrong body, no answer changed at `f64`, and no box closed over differing members by this change. The fixes are one test row (written, see MINOR 1), stale text, a tracker row left open, and one doc sentence.

## Findings

**MINOR 1. No row fails if the slack comes off the lift alone, with the first-order residue uncharged.** DEMONSTRATED, sure.
- Mutant: `shown(lift.abs() - slack, why)` for `shown(height - slack, why)` in `conic_bend_over`.
- It passes the 8 `conic_bend` rows and the 164 topo rows matching `bound_side`, `cone_fuzz`, `boolean::sectors` and `vtxfac`.
- It is a real fault. My reader hunt goes from 0 band faults to 94 flagged lines over 1,500 draws, though that count can include a few sampling-limited `OVER` lines.
- Cause: every new row that reads a side over a slack uses an arc exactly tangent to the plane. The one sloped row is a slack's tie, which passes no slack.
- The missing row is commit `6ca3af2d412` in `/home/user/rv-11980`: `a_slack_and_a_slope_both_come_off_the_lift`. It is green at head and red under this mutant.

**MINOR 2. The PR does what an open tracker row owes, and neither closes nor mentions it.** DEMONSTRATED, sure.
- The row is `work/honeone/conic-bend-side-reads-no-slack.md`. It owes "`conic_bend_side` … takes a slack, so the descent decides it over the slack", plus a row "of a conic flank tied with a held plane".
- The reading is done. The held-plane row at recl's site is not there by name. Close the row, or say what is left.
- `work/honeone/plan.md` lists it too.

**MINOR 3. The fuzz beside this reading still documents and tolerates main's behaviour.** DEMONSTRATED, sure.
- `boolean/cone_fuzz.rs`, `a_curved_bound_tied_with_a_sheet_reads_its_bend_against_the_exact_oracle`. Its doc says "off it, a conic's bend on a plane reads no side over the slack, `conic-bend-side-reads-no-slack`".
- Its arm `None if tie_len > 0.0 => ungiven += 1` lets a missing side pass.
- At head I read 0 ungiven of 119, 119 and 118 at its three tolerances. The allowance is now dead, and a return to main's reading would stay green there. That arm should be `wrong`.

**MINOR 4. `BendOver::Hidden` says more than is shown.** DEMONSTRATED, sure on the text, unsure that it matters.
- Doc: "The edge bends off the plane past the band, and by no more than the slack may take back."
- `height` is a lower bound, and a loose one on an ellipse. Witness: semi-axes 5000 and 1500, slack 0.3 zeros. The true rise is 2.9e-7, the shown height 1.003e-8, and the answer is `Hidden`. So the edge rises about 290 zeros.
- `metric::settle_held` takes the opposite view of a bound that a slack takes back: "no slack hid a side there, since a better bound may clear it", and it escalates.
- `Hidden` becomes `SideCode::On` in `measured_read`, and `Zero` under `Unparted::OnTheFace`.
- The window is one slack wide above the band, and main gives the same answer there, so nothing got worse. Reword the doc to "is *shown* to", and say why this bound is an answer where the charge's is an escalation.

**NOTE 1. `docs/predicate-dimension-audit.md`** still gives the `conic_bend` margin as the lift less the residue, under `conic_bend_side` alone. The margin is now also less the slack. BY-INSPECTION, sure.

**NOTE 2. The body undersells the change.** With real gaps of 0.3 to 1.1 zeros, about 23% of the rod readings leave another record (555 of 2,364), by −1, −6, −7, −13, up to −301, and +76 verdicts. The body describes only a slack "off zero by rounding" and shifts of 6, 7 or 13. Answers do not change. DEMONSTRATED, sure.

**NOTE 3. Off-target: closed boxes whose members part, by other predicates.** DEMONSTRATED, sure that main has them too.
- 6 of 415 chosen poses, all at gaps of 0 to 0.7 zeros moved by ±1e-10 or ±2e-10. The body is the same in each.
- First divergence, by `boxed` seed: `PlacementRead::ChartPlacement` (38, 43), `GermJoinRead::FootAhead` (63, 566), `EntersRead::Enters` Negative against Zero (475), `CarrierRead::PieceClearBy` against `PairWalkRead::HeldEnd` (548).
- Seed 256 is a seventh, checked on main by itself: `EdgePairPose::FoundRun` against `TouchZero`.
- `ChartPlacement` and `FootAhead` appear in no file under `work/`. I did not search for the others. They deserve a row beside `four-drawn-booleans-…`.

**NOTE 4.** A hidden reading takes up to two K samples of `ConicBendRead::Bend`, and a refused one three, where main took one. The K statistics gain near-band samples. BY-INSPECTION, likely.

**NOTE 5.** At plain `Interval`, nearly every whole Boolean of my poses panics while the operands are built, on main and head alike. So claim 3 at `Interval` rests on the reader alone. DEMONSTRATED, sure.

## The claims

1. **Height is a lower bound: holds.** 20,000 draws at ε 1e-9 and up to 6,000 each at 1e-6 and 1.37e-12.
   - Covered: circles and ellipses, axis ratios to 0.01, radii 1e-3 to 5e3, spans to a whole turn, leaning and tilted planes, origins 1e3 off.
   - I found the greatest slack that still shows a side, and compared that height with the sampled arc. The largest excess is 5.7e-9 relative at ε 1e-9, on arcs past a half turn, where my sampling misses the top by that much. At 1.37e-12 it is 9.1e-7 relative, which I put down to rounding and did not chase.
2. **Band counted once: holds.** At slacks of 0.3, 0.9, 1.1 and 3 zeros the side turned at height less slack = K·zero, with 0 exceptions. Over solids, **0 answers changed of 51,918 readings, 30,603 of them bodies**.
3. **One record: holds for this reading.**
   - Reader: 20,000 poses, each at `Interval` and `Sym<Interval>`, moving the slack, radius, tilt, lean and span alone or together, with both signs. 0 closed over differing members, 0 closed records parting.
   - Open though the sampled members read alike: 390 at `Interval` and 111 at `Sym`, mostly where the width is 1e-5 or more. For the slack alone 27 of 2,475, which I think are boxes whose zero end my members missed (not checked).
   - Whole Booleans at `Sym`: 415 seeds common to main and head, 152 of them unbuildable. **38 boxes that closed and parted on main now equal every member. None got worse.**
4. **`Hidden` at its callers: holds.** By reading, `Tie::descend` has three production callers, the three that the body names, and `read_down` has no other road. A hidden side read as *rides* is caught by a row. I met no wrong body.
5. **The slack's own tie: holds** by reading and by its row.
6. **Curved faces: no conflict found.** 9,552 readings of rods, tubes and countersinks against blocks whose flat side runs into a round wall at the shared corner: main and head answer alike. The two rules do differ in form (Style 1).
7. **Users' solids: nothing lost, nothing gained.** Rods, tubes, countersinks, counterbores, rounded blocks, pies and slanted cuts, six operand orders. I checked volumes against a 2D oracle or by complement, `validate_geometric`, `validate_pseudomanifold`, and a second operation. The only volume flags, 10 at ε 1e-6, are the same on main, and my absolute threshold is too tight there.
8. **Rows can fail: 3 of my 4 mutants are red.** Half the slack: red. The open reading asked for `Negative`: red. `Hidden` read as riding: red. Residue uncharged: **survives** (MINOR 1).

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. Q6 only for the disclosures in the body. The first two matter most.

- **Q1, likely.** "The slack hides it" is now said four ways in one descent: `metric::Refusal::{Slack, Moved}`, `TiedBy::Slack(Hidden)`, `BendOver::Hidden` and `Unresolved::Slack`. Two things are called `Hidden`, the `bound_side::Hidden` enum and the `BendOver` variant, and they mean different things. The rule "slack off, then the band" lives in both `settle_held` and `conic_bend_over`.
- **Q1/Q4, likely.** Those two homes disagree on the record. `settle_held` records the band's verdict and then the moved one, and leaves an escalation when the moved one is in band (`Refusal::Moved`). `conic_bend_over` leaves nothing at a point and one reading over a box. So a curved wall and a plane at one corner still follow different rules for the same event. I would look at `witnessed` and the jet's `settle_as` for the fault that this PR fixes.
- **Q7, likely.** `slack: Option<T>`: `None` and `Some(0)` are documented to read and record alike, and `Reading::slack()` already turns `None` into zero. The option buys only the `unreachable!` in `conic_bend_side`.
- **Q7, likely.** The `match past { Some if … Some if alone() … _ }` is hard to follow. The third arm serves both "no slack" and "the height alone fails", and `alone` is a closure so that it runs only sometimes. Two calls are bound to `let _`, for their effect on the record alone.
- **Q7, unsure.** `rd.slack.filter(|_| !jet)` drops a slack because the answer will be thrown away, and `Some(_) if jet => flat` throws it away below. One early branch for a tie that is not the band's would say it once.
- **Q2, unsure.** Three doc paragraphs explain what `Hidden` leaves on the record. That contract is in prose and in the two `let _` calls, and in no type.
- **Q3, sure.** See MINOR 1 and MINOR 3. The class is rows on slack that use an exactly tangent bound. I would look for it in the other slack rows of `bound_side`.
- **Q4, sure.** Beyond MINOR 2, MINOR 3 and NOTE 1, I found no text that relied on the slack being exactly nothing.
- **Q5, likely.** The module header of `conic_bend.rs` names only `conic_bend_side`, though the Boolean now goes through `conic_bend_over`.
- **Q8, unsure.** `Tie::descend`'s doc is now about 60 lines, and its slack paragraph states three rules for three kinds of tie.

## Run and read

- **Run:** the hunts above, main (68e3d227de6) against head; `conic_bend` rows; 164 topo rows by filter; the mutants.
- **Only read:** the callers, `one_sided`, `settle_held`, `given_reading`, the DESIGN and ERROR-DESIGN clauses, and the tracker rows.
- **Not run:** the two new sweep rows by name, whole suites, gates, clippy, and any K other than the default.
- `origin/main` has not touched `bound_side.rs` or `conic_bend.rs` since the merge base, and the PR head had not moved when I finished.
- **Kept, not pushed:** `/home/user/rv-11980`, commits `6ca3af2d412` (the row) and `7d1d362964a` (probes `bend`, `solid`, `boxed` and the comparers, under `probe/rv-11980/`). I removed my target directory and my main worktree.
