# Designer B — what an end is owed when the band reads it in its gap

## Recommendation

**An end in the gap is owed what Ev's stretch definition already gives it, and the debt belongs to the end's own reading, not to a root's run.**
Such an end is in a stretch but in no meeting. If its stretch holds one meeting inside the span, that meeting is reported. If it holds none, the end escalates on its own distance reading. It never answers a quiet "none".

Two changes make this true:

1. **The run reading says only what it decided.** Delete the `an_end_in_the_gap` fold in `carrier_distance::run_within_reading`. A run's end is a point of the run, so an end read in the gap that the pieces do not certify gives `Uncertified(Some(that end's diagnosis))`, exactly as a middle in the gap already does. `RunReading::Off` then means one thing: a point decided off.
2. **`curve_face::cross` reads each span end against the surface itself, once, for every door**, as `curve_pair::meet` already does (`pose::end_candidates`). On a surface with a distance:
   - end decided off: nothing owed;
   - end decided on: a meeting holds it (`OnSpan::End` or `Joined` at that end), else refuse;
   - end in the gap: its stretch holds exactly one inside meeting (a root whose run from the end is nowhere decided off), else escalate on the end's reading.

**Reason.** The 17 rows are not a run-certificate problem. The arc's start is 1–10 ε off the torus and the only root lies before the start, so the span's stretch at that end holds no meeting. C5 says that escalates. The code answers "none" because the curve × face lane reaches an end only through a root's run, and the fold then calls that run `Off`.

Terms: the *gap* is a distance in (ε, Kε], neither `Zero` nor a definite sign. A *run* is the carrier arc from a root to a span end. A *stretch* is a longest interval nowhere definitely off; a *meeting* is one everywhere definitely on.

## Premise check

- **"One case still reads two-valued" is narrower than the tree.** Three more places read an uncertified run as not joined: `cross`'s `three_ways` gate folds `Uncertified → Off` on every door but ConicTorus and ConicQuadric; `place_past`'s `read` closure, for located roots, is `on(run) == RunReading::On`; `topo::boolean::face_reading` passes `run_on` (a bool) to `place_root` for an apex.
- **"What the run should read" is one level too low.** The chord half of the end rule is three-valued (zero puts the root at the end, gap escalates, past is past). The run half got only two values. The missing middle is "root and end in one stretch, not one meeting". Whether that escalates depends on the end's own reading and on which side of the end the root lies, which a run reading cannot say.
- **The gap is not "off".** With `Zero` and definite-sign verdicts, a gap reading is undecided. The fold's own doc ("decides nothing about the run") agrees.
- **Battery not re-run; no build made.** Counts below are the lane's, from `work/oneround/log.md`.

## Worked example

Take an arc with a shallow crossing at root r, and start s read 3ε off the surface.

| Case | By Ev's definition | Main today | State B (delete the fold only) | State A (recommended) |
|---|---|---|---|---|
| r before s, run nowhere decided off (the 17 rows) | start's stretch holds no meeting: escalate | none | refuse | refuse, on the start's reading |
| r inside the span, run r→s nowhere decided off | one meeting takes the stretch: report it | Inside | refuse (Inside vs Joined differ in `place_by_runs`) | Inside |
| r before s, run decided off in between; s still in the gap | start's stretch holds no meeting: escalate | none | none | refuse |
| s decided on, run uncertified by budget, on a non-three-way door | meeting or refusal | none | none | refuse |

## Final states

**A — the end owns the debt (recommended).** Changes 1 and 2 above.
- Makes true: on any surface with a distance, on every door, `cross` answers no meeting at an end only where that end is decided off. `RUN_BUDGET` can no longer turn into a quiet "none" anywhere.
- Follows the same order as curve pairs ("each span's ends are read against the other first"), which C5 extends to faces ("a span meets a face along stretches as it meets a curve").
- Leaves possible: an inside meeting whose stretch reaches a gap end is reported `Inside` with no extent, as on main. Whether a meeting should carry its stretch is a separate question.
- Needs one new certificate: "this run is nowhere decided off", from the same pieces, with `piece_range`'s upper bound read against the escalation width.
- Refusal: a new decision on the end's distance, with the end's lever as recourse (move the vertex onto or clear of the face; tighten ε only conditionally).
- Reversible: yes, it is one post-pass in `cross`.

**B — the run owns it (delete the fold only).**
- Makes true: the reading is honest, and `place_by_runs` refuses on the two conic doors.
- Measured by the lane: exactly the 17 rows refuse on the 864 battery; on R2's 182,160-arc end battery 5,745 answers refuse, 5,612 with the end in the gap.
- Loses on three counts: it refuses the inside-root case Ev's definition reports; it misses the other doors, located roots and the decided-off-run case; and the debt still hangs on whether a root's run happens to reach the end.
- It is the smallest sound step, and a subset of A's code.

**C — keep the answers, be honest in the type.** The reading returns `Uncertified`; the door folds a gap end to "not joined" beside the `three_ways` fold. Makes `Off` mean one thing and the guess visible at one door. Leaves the quiet "none" where Ev's definition escalates. A holding state only.

**D — a run nowhere decided off joins.** The 17 rows would answer a meeting at the start. Loses: it asserts a vertex on the face from an undecided reading, and contradicts the end rule's "everywhere decided on".

## Ratified text

- **Stretch sentence** ("a stretch holding no meeting, or more than one, escalates", README C5): commit `57d65871ec`, 2026-10-16, "C5: Ev's definitions as given … (Ev on 5214)". Ev's own words. No change; it decides the question.
- **End rule** (README C5 curve × face clause; `span.rs` "The end rule"): commit `aece98e459`, 2026-11-30 (PR 7887, Ev's "sounds good!" per the parent row). I would add one sentence to both, not change any: *"An end the band reads neither on nor off the other object owns no meeting: its stretch's one meeting inside the span is reported, and where the stretch holds none the end escalates on its own reading."*
- **The fold itself** is not ratified: commit `c96f0774d9`, 2026-12-19, an orchestrator ruling in PR 9591's fix pass 2, explicitly deferred to this fork and chosen on refusal counts.

## Is this Ev's to rule on?

The principle has a plainly right answer inside ratified text: Ev's stretch definition plus D4's escalate-never-guess. It should still go to Ev as a short `[ev]` with a recommended answer, for three reasons: it adds a sentence to a ratified page; it creates a newly refusing class, measured in the thousands on a targeted battery (the log treats such classes as reported to Ev, citing PR 8299; I did not read Ev's words there); A versus B is a real preference: refuse uniformly, or answer the inside-root case as main does.

## Confidence

- A gap end whose stretch holds no meeting escalates by Ev's own definition: sure.
- The fold is the only place a run's end point is read differently from its other points: sure (code read).
- Non-test `curve_face` code never reads a span end's distance from the surface except through a run; `curve_pair` reads ends first: likely.
- B refuses the inside-root-with-gap-end case: likely (reading `place_by_runs`; not run).
- A refuses fewer of the 5,612 than B: unsure; A also refuses ends B answers (decided-off run, other doors), so the net count is unmeasured.
- The class is rare in real models (a vertex 1–10 ε off a face beside a shallow crossing): likely.
- The "nowhere decided off" certificate is cheap from the existing pieces: likely.

## Defects off the question

- `place_past`'s located roots read runs two-valued (the `read` closure): a located root past an end whose run runs out of `RUN_BUDGET` reads `Past` on all three readings and answers "none". By inspection, likely, not run. Belongs on the open P0 row, whose "P0 half is closed" line may overstate.
- `topo::boolean::face_reading`'s apex placement passes bool `run_on` to `place_root`: an uncertified run is quietly not joined. Same class, in SPLICE.
- The both-ways reading lives outside the rule's one home: `place_by_runs` calls `place_root` up to four times with hypothetical answers, and only curve × face gets it. `Span::place_root`'s `joined` should return the reading so every caller gets the consequence. A design row, P1 or P2.
- `cross`'s `three_ways` gate is the fold at door scale. Under A its quiet "none" is caught by the end pass, but an `Inside` that should be `Joined` is not.
- `conic_oracle::settled_meetings` "owes no meeting to an end in the gap" and so scores a quiet "none" there as right. Under A the judge should accept a refusal or a held inside meeting at a gap end, never "none".
- `slack_end_rows::an_arc_ending_in_the_bands_gap_reads_its_run_as_not_joined` pins the deferred reading (100 arcs) and flips under A or B.

## What I assumed

The lane's counts as logged; the 17 rows have no inside meeting in the start's stretch; I did not trace why the 13 P0 rows now refuse given the two-valued located path.
