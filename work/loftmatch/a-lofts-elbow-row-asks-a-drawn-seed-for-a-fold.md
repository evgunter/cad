---
id: a-lofts-elbow-row-asks-a-drawn-seed-for-a-fold
kind: issue
title: an_elbows_rims_turn_where_its_chords_leave_the_caps reds by its seed, since it asks 40 random tilts for at least one fold
status: closed
opened: 2026-12-26
closed: 2026-12-29
priority: P4
cost: E
pr: 12204
---


Found by the lane of PR 11608 in sweep's slow set at the default ε: red in two of three runs ("5 turned, 0 folds" and "8 turned, 0 folds"), green in the third. That PR touches nothing the row reads, since the row builds lofts alone.

`an_elbows_rims_turn_where_its_chords_leave_the_caps` (`crates/sweep/tests/a_lofts_turns_against_its_slices.rs`) draws 40 elbows from a seed that varies, and ends on `assert!(turned > 0 && folds > 0)`. The body of its loop is a search for a counterexample, which wants a seed that varies. Its last line asks for a witness, which wants a fixture (`docs/prompts/implementer-discipline.md`, "Writing tests", shapes 1 and 3). A fold is rare among the elbows drawn, so the row goes red by its seed and says nothing about the loft.

**The fix:** one elbow that is known to turn and one that is known to fold, written down as fixtures that ask for their own answer, and no floor on the sweep. A search over the row's own draws finds both.

*Not checked:* whether a fold was more common when the row was written. If something has since made the folding elbows refuse at the stacking door, whose refusals the loop passes over, the count would fall for that reason too.

## Closed (2026-12-29)

The sweep has no floor. `an_elbow_that_turns_is_parted_and_one_that_folds_is_refused`,
beside it, holds one elbow that turns twice along a cap and one that folds.

What was not checked: over 800 draws at the default ε, 119 elbows turned, 59
folded (7.4%), and the stacking door refused none. The row's draws are the same
now as when it was written, and `crates/sweep/src/loft.rs` and `skin.rs` changed
nothing of the stacking door since PR 11608's base (read in the diff; the older
kernel was not run). At 7.4%, 40 draws hold no fold in about one run of 22, so
two in three was an unlucky sample or something not found here.
