# Delta review of PR 11827

You reviewed PR 11827 in evgunter/cad at ad7432dd78665191b2b3d5ab7c09b70e9443bc3c. Your report and what was decided on
each finding are `probe/briefs/11827/findings.md` on `boxfinish/briefs` at 4e9ed50f69e2980167ad66c503afe7082ac2b8f9.
**FROZEN HEAD 9955a9d780ee85a0f61773164a74fe5df0d05bbd.** The body on GitHub may still be the old one; the module docs
of `crates/geom-brep/src/curve_pair/pose.rs` ("Two lines") say what is claimed now.

The fix pass is more than your findings: each of two lines is now asked how the pair stands along it (`Laid::stand`), a
line that answers speaks for the pair (`either`), and the record holds that one answer (`EdgePairPose::LinesLie`,
`Lies`). The crossing of two lines is their closest pair, each edge asked with its own point (`Found::read_placed` with
`Backed::ByItsGap`, `lines_gap`). Read `git log --first-parent ad7432dd786..9955a9d780e`; the two merges of main are not
under review, but how the code meets main's `Seat` and `read_end` is.

## Claims to falsify

1. **Your findings 1, 2, 4, 5 and 6 are cured**, by your own hunts and mutants run on this head.
2. **A box and its members record one answer**, but for the kind of
   `work/boxfinish/a-box-of-two-lines-end-to-end-records-neither-where-a-member-is-one-line.md`. That row names six
   readings the other way (the box one line, members at `f64` neither) and leaves them to rounding: say in a few lines
   whether that is so. A box that answers over a member which does not is a fault wherever it comes from.
3. **`either`'s argument**: whatever the line that was passed over left open is true of the answer given, at every member,
   for each `Stand`. In particular `Ends`, where the crossing is left out, and `One` against `Parts`, `Crosses`, `Leaves`.
   Turn the order of `rank` about and say which rows and which draws hear it.
4. **The order of the two edges chooses no answer**, nor a list of meetings, nor a record.
5. **The crossing's two points**: with shallow lines (sine near ε over the span, and below) and with a crossing in the
   band of an end, no meeting of main is lost at `f64` that is a meeting, and none is given that is not. Judge it by an
   oracle that owes nothing to this code. `Backed::ByItsGap` answers "no meeting" where `ByOnePlane` refuses: is that
   right wherever a pose of two lines gives a `Root::Crossing`?
6. **`run_left_open` ahead of the refusals** drops no refusal that a caller needs, at K = 10 and at a K near 2.
7. The new rows go red for the faults that they name, and none rests on the code under test for its truth.

## How to work

- `docs/prompts/reviewer-style-lane.md` in full, for the style half, on the delta. `pose.rs` has grown: say what in it is
  said twice, and what could go.
- A worktree and a target directory of your own (/home/user/rv-11827); every cargo command under the box's build lock.
- Your own draws and mutants are what is wanted, not the lane's battery again. Three ε for a hunt: 1e-9, 1e-6, 1.37e-12.
- Push nothing, comment nowhere on GitHub, change nothing on the PR's branch, name no model.
- **Report, at most 60 lines**: verdict (APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS, REJECT); each claim held or
  broken and how; findings MAJOR / MINOR / NOTE with file:line and how shown; a `## Style` section with confidences; the
  rubric (structure, tests, honesty, 1 to 5); what you did not look at.
