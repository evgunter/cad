# Review brief: PR 9799, a crossing's side of a trim edge is asked of the curve against the edge

- **The PR:** 9799, branch `scalar/a-crossings-trim-side-is-asked-of-the-curve-against-the-edge`, FROZEN HEAD `a52814f0f6ac8773668ff918c009a9e4d6876882`. Main is merged in at `7a3eb16a9af`. Diff: `git diff origin/main...a52814f0f6a`. The PR body is the author's account.
- **Unit row:** `work/scalar/a-spline-crossing-on-a-trim-edge-within-its-reach-refuses.md` (P1).
- **Implementer briefs**, on `scalar/briefs`: `a-crossings-trim-side-rescope.md`, and behind it `a-crossings-trim-side-is-asked-of-the-curve-against-the-edge.md`. Where they differ, the re-scope holds.
- **Tier:** DUAL, letter H, FULL. Two reviewers read this head at the same time from this same brief. Do not look for the other's branch or report.
- **Ratified text:** DL5.2 in `crates/geom-core/README.md`, as ruled on PR 9181: from "Nothing is decided from an admitted proposal" to "the reader refuses as unresolved at the band".
- **Your rows** go on `scalar/review-trim-side-<your label>`, pushed. Commits there carry no trailers. Your report names no model.

## What the author is still measuring

These run beside your review, so do not repeat them in full: the count of refusals over the whole suites, `demos/tour` and `demos/wild`; the wall time of both suites against main in release; the exact oracle on the 1 km, 56-band body. If a targeted probe of yours touches one of them, report what you saw.

## Claims to falsify

Each is my belief about the head, not a finding.

1. **The order is the ruling's.** `face_reading::trim_side` reads: the crossing's own point on a member; the curve over its part near the surface meeting a member; the pass showing it apart from every member; else a typed refusal. No step decides by a length with the crossing's sine in it, except as a bound that can only include too much.
2. **The run holds what it must.** `curve_face::Stored::near` holds every candidate for the crossing, and all of the curve joined to it within the band of the surface. It is sound where the probes step over a dip, where `over` is set, at a cone, and where the surface has no distance (a spindle, a spline), at `f64`, `Interval` and a dual.
3. **The prefilter leaves out only what cannot matter.** `boundary_near` drops a member only when it is decided farther than the escalation from every point of the run. Check the speed bound it uses, a rational spline, and a run whose middle is far from both ends.
4. **An end of the run is not mistaken for an end of the span.** `trim_side` ignores meetings the pass gives as `Hit::End`, but the span it hands the pass is the run, whose ends are often interior points of the edge. No meeting is dropped that way. Where the run does end at the edge's own end, the end rule really has told the crossing apart from it.
5. **The split point is sound downstream.** When step 2 answers, the stored parameter and point are the boundary meeting's, not the crossing's, and the crossing's own candidates are dropped.
   - Nothing downstream still takes that point for the crossing's certified root, or needs the reach that is gone.
   - Two crossings near one trim edge do not both split at the same meeting.
   - The other operand's reading of the same edge pair agrees on the point.
6. **"Two meetings" refuses only what is unresolved.** `TWO_MEETINGS_OF_THE_TRIM` fires where two meetings on the run stand apart. A long run in the band of the surface, crossing two trim edges well apart, is the case to try. Also compare the fallback for a member the pass could not read: it returns the first point that reads on a member, without that check. Is that sound?
7. **`Span::beside` only finds a place to read.** No answer rests on it where the trim's own reading does not confirm it.
8. **`spline_interior` may read at the meeting's own point.** The reason given is that the boundary pass read the whole edge clear. Is that so on every path that reaches it, and at `Interval`, where the meeting's box is wide?
9. **Nothing was lost with the deleted rows.** `contain/reach_rows.rs`, `a_spline_face_meeting_is_read_against_the_rim_for_every_parameter_of_its_box` and the `Reach::bands` rows pinned guarantees. For each: is it still wanted, and what holds it now?
10. **What moved is what the body lists,** and each move is the ruling's. Name any answer that moved and is not listed, above all one that went from a refusal or `OnEdge` to `In` or `Out`.
11. **The rows can go red.** Skipping step 2 reds the #8145 row. Reading step 3 at the point alone reds the 5ε row. Find a change to `trim_side`, `near_surface` or `boundary_near` that stays green and should not.
12. **The deviations are honest.** At `Interval` a straight cubic in the band's gap refuses as `Exhausted`, filed in `work/cpair/`. Is the filing accurate, and is the refusal typed for the user?
13. **The README's `curve_face::Stored` paragraph** says what the code does and changes no ratified decision.

## Out of scope

`joined_on_face` (SPLICE's `work/splice/a-joined-runs-boundary-meeting-is-not-read-as-its-event.md`), PR 9147's root pose and stretch, span ends, two close roots, and DL5.2's own text. Report a defect there as a NOTE.

## Running things

- Do not wait for hosted CI: its queue is hours long, and the PR is a draft. `aa81169d980`, an earlier head, had three reds that the last commits are meant to fix: `every_withdrawn_tolerance_stays_withdrawn`, a slow-set entry with two gates (`cover-kind-match`, `reader-door-catches`), and `every_predicate_a_subtract_logs_has_words_or_a_reason`. Check that they are fixed.
- Memory and disk are tight. Keep one target directory, build with `CARGO_INCREMENTAL=0`, and limit the jobs if a build is killed.
- Aim to report within about two hours. If a claim is not settled by then, say so and what would settle it.
