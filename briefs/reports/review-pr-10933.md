# Review of PR 10933, a bound answers only on the side that it bounds

Head `56eac22340f`, base `907688377501`. Rows: branch `scalar/review-bound-side` (`cda02dd79d`, one commit on the head). They are five rows, all red at the head. Two of them were run at the base and are green there.

## Verdict: APPROVE-WITH-FIXES

The rule is sound and nothing wrong certifies. I found no lost refusal and no definite answer on a lone bound. What fails is the record beside the answer: in three places an escalation is left, or is left open, where the answer is settled. The drive reads the log before the refusal.

## Findings

**1. MAJOR, DEMONSTRATED, sure (record) / likely (drive). A measured miss is logged behind the bound's own escalation.**
`closed_bound::verdict` (`crates/geom-brep/src/pcurve_cache/closed_bound.rs:664`) decides the bound first. Past the band that now logs an escalation. Only then does the grid show the miss and return `MissLocated`. Before, the record held a definite `Positive`.
- `classify_replay` (`crates/editor-core/src/drive.rs`, read (1), `log_read`) returns on a node's *first* escalation, before the error or the verdicts are looked at. So a leaf that a measured miss settles is now bisected. By reading, the base settled it as a turned decision (`FlipCrossing`).
- This contradicts the PR body ("a miss that a *measured* residual shows is still definite") and the P2 row, which gives `closed_bound::verdict` as the site that "already does this" and "would end it at once".
- Row: `pcurve_cache::closed_image_rows::a_measured_miss_leaves_no_escalation_ahead_of_it` (a harmonic image 1e-3 off, at `f64` and `Interval`). Green at the base, red at the head at both scalars.
- I did not drive a document through it, so the leaf's fate is by reading.

**2. MINOR, DEMONSTRATED, sure. An area wholly in the sliver is sent back for more rounds.**
`TwoEnds` is "never final: the ends close as the box narrows" (`crates/geom-core/src/predicate.rs`, above `:1272`). That does not hold where both ends lie in the sliver. Both ends hold for every member of the box, so the quantity is in the sliver at each of them.
- `face_extent` (`crates/geom-brep/src/props/quad/run.rs:269`) was final there. Now `refinable` (`:861`) says yes, and `Run::ask` runs its rounds to the end for the same refusal. `refinable`'s own doc gives the argument that none can decide it.
- In a drive the same reading is a bisect where it was a terminal sliver.
- Row: `props::quad::run::extent_in_the_sliver::an_extent_wholly_in_the_sliver_is_not_refined`. Green at the base, red at the head.
- `allowance_rows.rs:680` pins the wrong side for `between(5e-9, 5e-9)`. `free_identity`'s doc states the right one. For `at_most` and `at_least`, open is right.

**3. MINOR, DEMONSTRATED at the head; base by inspection; sure. A loop tube that places a cut-in now leaves escalations at `f64`.**
A contiguous loop that crosses the meridian plane always has a piece across it. That piece was `Ok(Zero)`, which passes. It is now `InBand`, which is kept, and `Answering::First` splices a kept rung's log live even when a later piece answers (`interior_cuts.rs`, `some_piece_wholly`).
- A loop of 12 boxes read from each starting piece is placed all 12 times, with 1 or 3 escalations each time. The PR's own row uses a tube with a gap and misses this.
- It falsifies "at `f64`, a passing decision: nothing, neither the answer nor its record".
- The lane exists only at `f64`, and I found no reader of an `f64` log that acts on it. Hence MINOR.
- Row: `loop_tube_rows::a_whole_loop_that_places_a_cut_in_leaves_no_escalation`.

**4. MINOR, DEMONSTRATED, sure. At the recording scalar an undecided bound leaves a definite sample.**
The branch that asks the scalar and drops the answer (`predicate.rs:1321`) records a `Definite` sample at `Probe`. `at_most(1.0)` escalates and leaves `Definite(Positive)`; `at_least(0.0)` leaves `Definite(Zero)`; `between(-1, 1)` and `upper_bound` leave `Definite(Positive)`.
- `less` asks up to twice (`:1342`, `:1346`), so `less_between` leaves two samples for one decision when it answers `Negative` or `Zero`, and two opposite ones when it is undecided.
- Verdicts and escalations themselves are right: one per decision. "With no stray sign beside it" is false for samples only. `two_ends_leave_one_record_and_no_stray_sign` does not run at `Probe`.
- Rows (feature `probe`): `review_bound_side::{a_two_ended_decision_leaves_one_sample, no_sample_says_a_sign_that_was_not_answered}`.

**5. MINOR, DEMONSTRATED, sure (text) / unsure (how many doors show it). At `f64` an undecided bound tells the user to split a box that does not exist.**
`over_ends` always makes an enclosure, and the ending reads the lever off the margin's kind. At `f64`, `at_most(1.0)` reads "Recourse: subdivide the parameter box for a tighter enclosure, or move the geometry".
- Check 4's envelope is not affected in its own ending: it routes to `Unsized::Bound`, the kernel-limit text. `Unsized::Defect` read at rest does pick `BOX_SCALAR_RECOURSE` by the same kind (`crates/geom-brep/src/recourse.rs:500`).
- Row: `review_bound_side::an_undecided_bound_at_f64_names_no_box`.

**6. MINOR, DEMONSTRATED (mutant stays green), sure. Nothing in geom-core's lib rows holds the "scalar's own count".**
Replacing `let _ = asked.sign_within(against)` with `let _ = asked` leaves all 1112 geom-core lib tests green. Either the count matters and is unpinned, or the branch only does what finding 4 describes.

**7. MINOR, BY-INSPECTION, sure. Two test premises were weakened.**
- `crates/topo/src/transform.rs:1038` accepts `ResidualExceeded` or `Escalated` for both cases. Each case has one answer: `FidelityU` is a bound and `MapResidual` a measured residual. The row would pass if `MapResidual` became undecided.
- `a_boxed_touch_against_a_torus_decides_zero_over_its_minor_radius` dropped its premise that the enclosure is wider than 0.1. A fixture that stopped carrying the box would now pass.

**8. NOTE, BY-INSPECTION, sure. A refused envelope leaves more than one escalation.** `envelope_verdict` logs its own, then `first_over` (`pcurve_cache.rs:8533`) or `placement_check` (`:9362`) logs `EnvelopeRead::Term` ones to choose a name. The PR says one. The first is the right one, so nothing downstream moves.

**9. NOTE, BY-INSPECTION, likely. An infinite upper area.** `Interval::point(hi) / …` (`run.rs:283`) with an infinite `hi` should give an invalid margin, where a positive lower end alone passed at the base. I did not find a face that reaches it.

**10. NOTE, BY-INSPECTION, sure. Rows elsewhere name what is gone.**
- `work/pcert/readers-of-the-stated-image-lever-match-escalated-alone.md` is wholly about `StatedImageUnsettled`; this PR appears to close it.
- `work/measuredoor/a-wall-grazing-a-plane-face-leaves-its-volume-uncomputable-at-1e-12.md:32` sends its reader to `props_chart_junction_open`.
- `work/scalar/certificate-bound-fields-hold-limb-bounds-as-t.md:24` names `Margin::bound`.

## Claims

1. **No refusal is lost: held, by reading.** Traced: `walk_certify_refusal`, `run_image_refusal`, `TurnUnread::of`, `net_bound_refusal`, `LoopsApart::decided`, tier 3's classifiers, `not_owed` (it excuses only `FittedLaneUnsupported`), `ssi_refusal`, `refine_by_certificate`. All still refuse. Some refuse under another name: `run_image_refusal` ended a row off its place as an invariant break and now ends it as the join's escalation or "not yet". Not traced: editor-core's refusal kinds beyond the drive.
2. **No definite answer on a lone bound, none lost: held.** Swapped, NaN, infinite and equal ends were tried at `f64` and `Interval`. The two scalars differ only at `[inf, inf]` and `[-inf, -inf]`: definite at `f64`, invalid at `Interval`. Reversed ends that both lie in one definite class still answer (`between(2, 1)` is `Positive`).
3. **A passing decision at `f64` is unmoved: falsified** by finding 3 for its record. `require_junction_closed` and `face_extent` pass as before by reading, except finding 9.
4. **One verdict where there was one: held for verdicts and escalations, falsified for samples** (findings 4 and 6).
5. **`free_identity`: held, by reading.** Final in the sliver is right, for the reason in finding 2. The other two-ended doors are the ones that are wrong.
6. **`less_between`: the sign logic holds.** The ends can disagree with neither in band (`0.375` less `[0.25, 0.5]`), and that is undecided, as it should be. PR 10920 will meet finding 4's double sample.
7. **What an `f64` user reads: partly.** See finding 5. The P2 row is honest that nothing ends the split, but wrong that `closed_bound::verdict` already avoids it (finding 1).
8. **Bands: held.** P1 is the default for a gap that a design page marks *Not yet* (`work/README.md`, Priority). P2 fits the other as interval propagation; finding 1 should be named in it if it is not fixed here.
9. **The rows catch the mutants: held in geom-core.** All five go red: `at_most` past the band as `Positive` (2 rows), the lower end alone in `between` (2), escalations over ends final (9), `decide_miss` answering `Shown` in band (1), `less_between`'s ends swapped (2). My sixth stays green (finding 6). The loosened row pins neither answer (finding 7).

**Suspected and not found:** that a section certified after refinement gains escalations. Over 32 poses at the base, certified sections already carried in-band ones, and no hull bound past the band appeared at an earlier round in the 8 poses that I ran at the head.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Not exercised: Q6, Q8. **(\*)** marks those that matter most.

- **(\*) Which door does a bound want?** (Q1, Q7; `predicate.rs`, the doors from `at_most` to `floor`; likely.) `at_least(x)` and `floor(x)` both take a lower bound on a length, and differ in whether the caller wants a sign or a miss. Each doc is clear alone, but neither points at the other. The README row lists four doors and leaves out `floor` and `upper_bound`.
- **(\*) `upper_bound` is a step in its doc and not in its name.** (Q5, Q7; `predicate.rs:1798`; sure.) The doc says *Not yet* and names its row. At a call site, `Margin::of(x).upper_bound()` reads as the natural door for an upper bound, more so than `at_most`. Four callers already use it.
- **(\*) "Never final" and "are final" stand in one type.** (Q4, Q5; `TwoEnds`' doc against `free_identity`'s; sure.) The first gives a reason that the second refutes. A reader has to work out which one is the exception.
- **`free_identity` is now two things.** (Q1; `predicate.rs:1766` and `:4612`; sure.) One is a margin door and one a scalar's method, with different arguments, and the first calls the second.
- **Dead arms may be left behind.** (Q4; `crates/topo/src/validate.rs:4989`, `pcurve_cache.rs:3676` and `general_lane_refusal`; likely.) `refuses_on_a_bound` asks for a *definite* refusal on a bound, which this PR sets out to abolish. The `ResidualExceeded` arms for `Envelope` look unreachable for the same reason. I would look through every match on a bound's definite refusal.
- **`stated_refusal`'s doc describes the old ending.** (Q2, Q4; `crates/geom-brep/src/certify.rs:6369`; likely.) It says that a sup which cannot clear the band ends as `NoGeneralLane`, "not yet".
- **A row's name and message no longer say what it asserts.** (Q3, Q4; `crates/topo/src/pcurves/fitted_arm_rows.rs`, `a_stored_fits_refusal_is_the_lanes_gap_under_either_label`; sure.) It now expects an escalation and still prints "the lane's gap".
- **Discarded results carry meaning.** (Q2; `predicate.rs:1321`; sure.) `let _ =` on a decision, with a comment to say that the side effect is the point, is hard to tell from a mistake.

## What I executed

- Head: geom-core's `allowance_rows` (22 of 22 pass) and my rows with `--features probe`; my geom-brep rows; topo's lib rows matching `transform::`, `spline_trim::`, `pcurves::`, `interior_cuts`, `validate::` (391 pass, and the 1 failure is my row).
- Base: my geom-brep rows, with the two results in findings 1 and 2.
- Six mutants, each against all of geom-core's lib tests.

**Not run:** topo's base build (30 minutes for one row, so finding 3's base side is by reading); topo's integration rows, so the restated ones in `at_rest_pcurve_rows` and `m6_3_chart_completion` are still not re-run; all of geom-brep's suite; sweep, editor-core, the slow rows, clippy, the gates and the docs; mutants in geom-brep's or topo's callers.

## Deviations

- After the runs, `cargo fmt` reflowed the row files and I removed one geom-core row (the edge ends at infinity, reported under claim 2). The pushed files were not rebuilt after that.
- The geom-brep and topo rows sit in the files they test, because the functions are private.

**Correction by the reviewer (02:56Z):** the branch holds six rows, not five: three in `geom-core`, two in `geom-brep`, one in `topo`. The `geom-core` rows were rebuilt as pushed; the others were not rebuilt after `cargo fmt`. Verdict and findings are unchanged.
