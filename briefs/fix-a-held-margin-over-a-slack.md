# Fixes for PR 11189 (held margins answer the side the bound shows)

The review is `briefs/reports/review-pr-11189.md`, on this branch: APPROVE-WITH-FIXES. Read it whole. Your branch is `scalar/held-margins-answer-the-side-the-bound-shows`; its freeze ends now, so bring what stands on `-fixes` onto it. Merge main once, before the runs.

## 1. A slack at a lever that is a bound shows nothing (finding 1; this one changes an answer)

I read it through and it holds. `bound_side::read` settles the charge by `settle_charge`; the charge `d` clears the band at a `ChargeLever::Bound` or `Formed`; the slack then moves it into the band or past it, and `settle_held` says `Refusal::Slack` or `Refusal::Moved`; `read` makes a `TiedBy::Slack` of either; on `FaceBend::Fitted` the descent is `Unresolved(Uncertified)`; and `measured_read` hands on `SideCode::On`, `given_side(.., OnTheFace)` a `Zero`. A better bound of the same arm reads the bound off the face. So the bound picks *which* answer comes, which is what this PR is against (DESIGN `[failure]`, `[types.unrepresentable]`).

The rule: **a charge at a bound that does not stay past the band once the slack is taken from it has shown nothing, and escalates as `charge` in band does.** One way: in `settle_held`, where `d` itself holds a bound (ask it of `d`, before the slack goes in, since the slack is always entered as a bound), a moved reading that does not keep the sign is `Refusal::InBand` with the escalation of the moved margin's `lower_bound()`. `d + slack` is no upper bound there, so `Refusal::Slack`'s two ends are not two ends either. Take another way if it reads better; the line between a lever that is read (unchanged, to the last answer) and one that is a bound is what matters.

- Row: the reviewer's `a_shorter_arm_never_puts_on_the_face_what_a_longer_one_reads_off_it`, and one through `measured_read` at `Bound(1.0)` and slack 1e-3, which refuses. Beside them the same scene at a lever that is read, which answers as today.
- `charge_clears` (`sectors.rs:3904`) then refuses by `BooleanDecision::PierceCurvature`, which it hands on: say so in its doc, and check that `recl.rs:1935` has nothing after it that relied on the `On`. `vtxfac::partner_side` and `FaceDatum::given` (the held face) hand `None` where a charge escalates: follow both to what the cone does with nothing.
- **Say what it costs.** Over the fast sets of `topo` and `sweep`: how many reads take the new refusal, and which bodies are refused that main accepts. Name each. If a sound everyday body is among them, stop and send me the scene before you go on.
- Look for the scene that the reviewer did not build: an operation that reaches `recl` with a spline sheet and two vertices apart by a slack. Half an hour at most. If main builds something wrong from it, send me that at once.

## 2. Text that says something else than the code

- Finding 2: the tracker row's table (`bound_side::read`, `cut_ray`, `settle_held`) and "the seven `Held` sites" in "What is left".
- Finding 1's sentence in the body ("on a spline face its descent refuses as uncertified"): true after 1, and say then by what.
- Finding 6: the contact doors' reason. Where `x` is below zero the product is a bound from *above*, and what leaves it open is that `x` is an end of a hull. Say that, in `factor_crosses`, `end_read_factor` and `carry`.
- Finding 7: the passing set at `sectors.rs:3641`. Do not quote `SizedPass::Zero` for a door that passes `Negative` too. If no member says it, say it in words.
- Finding 9: "a state of the face only at a lever that is read" and "a real `Zero`" are true of a ball. A lever that is read is the least radius over every direction, so elsewhere it charges at least what the face bends along this one. Say that.
- S1: prose about the charge's verdict that names no lever: `charged_read`, `datum_code`, `charge_clears`, `vtxfac.rs:1168`, `Hidden::Across`.
- S7: the two doc lines past their width.

## 3. Rows

- Finding 4: `a_bound_arm_decides_no_sign_against` calls `end_read_factor` too, or stops claiming it. Prefer the call.
- Finding 5: `a_charge_in_band_is_final_only_where_its_lever_is_read` and `a_crossing_arm_off_a_chart_leaves_its_refusal_open` go through `.lower_bound()` and pin `(false, false)` at the bounds.
- Finding 8: `a_bound_within_a_spline_faces_charge_names_no_ray` says in its doc that its codes are set by hand and that the kernel reads that edge as `Out`.

## 4. The body

Say plainly: which sites have no row that can go red (`crossing_sign`, `end_read_factor` unless you pin it, `carry`, the held pierce, the envelope marks), and that `crossing_sign`'s door and the envelope marks change no answer; that `cut_ray`'s fault is the function's and no body is known to reach it; that the comparison shows equal logs over what it ran, and not at the last two sites.

## Not taken

S2 (the safe reading is asked for and not the default): the direction of a bound is the caller's, so a default cannot know it. One sentence on the tracker row under "What is left". S3, S5: leave.

## Then

Push to the PR's branch, and send me the head with: the count of 1, which suites ran at which head, and both ε (1e-6 and 1.37e-12) for the new rows. I read the delta and merge. No new review.
