---
id: a-lofts-elbow-row-asks-a-drawn-seed-for-a-fold
kind: issue
title: an_elbows_rims_turn_where_its_chords_leave_the_caps reds by its seed, since it asks 40 random tilts for at least one fold
status: open
opened: 2026-12-26
priority: P4
cost: E
---


Found by the lane of PR 11608 in sweep's slow set at the default ε: red in two of three runs ("5 turned, 0 folds" and "8 turned, 0 folds"), green in the third. That PR touches nothing the row reads, since the row builds lofts alone.

`an_elbows_rims_turn_where_its_chords_leave_the_caps` (`crates/sweep/tests/a_lofts_turns_against_its_slices.rs`) draws 40 elbows from a seed that varies, and ends on `assert!(turned > 0 && folds > 0)`. The body of its loop is a search for a counterexample, which wants a seed that varies. Its last line asks for a witness, which wants a fixture (`docs/prompts/implementer-discipline.md`, "Writing tests", shapes 1 and 3). A fold is rare among the elbows drawn, so the row goes red by its seed and says nothing about the loft.

**The fix:** one elbow that is known to turn and one that is known to fold, written down as fixtures that ask for their own answer, and no floor on the sweep. A search over the row's own draws finds both.

*Not checked:* whether a fold was more common when the row was written. If something has since made the folding elbows refuse at the stacking door, whose refusals the loop passes over, the count would fall for that reason too.
