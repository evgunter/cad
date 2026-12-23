(9816 reviewer) Delta review.

**Verdict: merge after named fixes (F1, F2, F3, F4). No MAJOR.**

What I ran and what I only read:
- Run: 6f0a1cd88 (kernel rows), then c96178cb7 (kernel rows, 27 rows from dsc_checks and the uncountable pin, Python test_checks / test_ty / test_binding_census / test_stubs).
- Read by diff, not run: 97e3a6073, 917c50d01 and e0c86def5, which landed while I was testing.
- Not done: I did not drive the app this round. The viewer claims rest on reading the code and offers.rs. I did not run the viewer's tests or the ignored voxel sweep.

## Open at e0c86def5

**F1, should-fix (sure). A Python test is red.** `tests/test_checks.py:400` expects `node {full},` in `repr(finding)`, and `CheckFinding.__repr__` now says `body #55:…`. I saw it fail at c96178cb7. Neither the row nor `__repr__` has changed since. Fix the row.

**F2, should-fix (sure). Python still writes two counts for one body.** `Doc.assert_quieting` (`src/py/doc.rs:1709`) never asks `Quieting::held_in`; the viewer does. Run at c96178cb7, method unchanged since:
- the same claim asserted twice gives two assertions (9 nodes, then 11);
- a claim found before a failing `solids(u) = 1` was written goes in beside it.

An ordinary script can reach this. When a family's members all come out in two, every member's finding carries the same `solids(xs) = 2`, so a loop answering each finding of one report writes one copy per member (from the code; I did not run that loop). At least return or refuse on the held assertion. For the second case, `Recount::edit`'s "outdated" refusal is the model.

**F3, should-fix (sure of the behaviour; the reading of the text is yours). An assertion is cited for a body it says nothing about.** A plate is cut twice, and only `solids(c2) = 3` is written. The only finding is then a note on the FIRST cut: "Subtract c1: comes out in 2 separate pieces; quiet: Assertion … says so". That assertion says 3, of another body, and c2's own break is not noted at all.
- DESIGN `[assertions.quiet]` says a finding is quiet under a count "over that body, with `n` the count found". CHECKS now says a count speaks "for that body and its copies … and for no other".
- Cause: `answered` (`pieces.rs:586`) hands the assertion to `origins(at)`.
- Staying silent about c1 looks right to me. The note should sit on c2, the body the assertion counts.

**F4, should-fix (sure). The PR body describes the old rule.** It still says a `∪` states "the most any one operand does" (twice) and that "`Error` stays legal", and it quotes the old sentence. It does not mention `Recount`, the member claims, or `subject_body`'s new signature.

**N1, nit (sure). `assert(2 = solids(x))` is not heard.** `related` (`at_rest.rs`) reads the measure only on the left. The finding stays loud, says "nothing in the document says it should", and the button adds a second count. This needs a hand-written assertion.

**N2, nit (likely). The words can lead nowhere.** Where `solids(xs) = 1` holds at two members and fails at one, the recourse is "change Assertion …, which counts them and fails", but no number rights it: the count has to be split per member. The same words are right for a named or computed number.

## My interim findings: all three closed by e0c86def5 (read, not run)
- Member already counted: `whole` now requires that no member has a count.
- `Recount::edit` refuses `recount_outdated`. One correction: I said Python could write over a formula. I found no way to edit an assertion's bound from Python, so I only showed that one through Rust.
- Through a copy: `copied` maps a placement or a mirror image to its body, and a failing `solids(copy) = 3` is what gets rewritten.
The rows the lane added cover each one.

## The six claims
1. **Holds.** My earlier rows are green at c96178cb7. S1 and S2 pin the stated limit, with the filed row. The two missing pins are in: blends and shell, and the uncountable guard at ±0.1 (green in seconds). I did not re-run the mutants to see them go red.
2. **Broken in Python (F2).** The kernel and viewer breaks are fixed as above. A named or computed count, an inequality, and two failing counts are all pointed at and never rewritten. The viewer draws a button only for the current run, and Undo is one step (offers.rs). By hand, two counts can still be written, and then one is pointed at.
3. **Holds.** Four pads apart take one press. When the row grows, the plain count fails and one press changes it (offers.rs, 2 to 3). A row of holes raises nothing.
4. **Holds for names.** Split halves and members, member 0 included, are named the same way in the sentence and the button. F3 is the one untrue note.
5. **The shape is right, apart from F2.** `body`/`member` replace `output_ix`, and `quieting` / `recount` / `failing_count` are each `None` when they don't apply. The stub agrees (ty, census and stub tests pass). I found nothing a caller could do before and can't now, beyond what was ruled out; `subject_body` now also reaches a family of splits.
6. **Holds.** The `[assertions.quiet]` paragraph is word for word that of `ux/ev-holes-checks`. No other sentence in DESIGN.md changed, so none decides anything new.

## "A holding count states exactly n" (d52663afc): holds
Tried on a set of two with one part cut away and said to be one:
- a further cut that breaks the part is found at that cut (2 against 1);
- the same through a copy, whether the count is on the body or on the copy;
- in a set beside another part it states 1 + 1, and the cut gives 3 against 2;
- deleting the assertion takes the finding away again;
- a break that was answered, then removed and said to be one, leaves no stale note after a new break.

Consequence worth knowing: delete the lower count after answering the later cut, and that cut's note disappears too, though its own `solids = 2` still holds. That is harmless.

a3361fb7a's one conflict (`selects_what_it_makes`) is resolved correctly: `Recount` creates no node. 97e3a6073 had no conflicts.

## Style
- `crates/pncad/src/document.rs`: two re-export comments were edited into overlong lines (the `Recount` one and the `subject_body` one). Re-wrap them.
- With no document at hand, a body is now "read 000000000004" where it was "operation …". "read" is a weaker noun for a body.

## Tests
Branch `ux/connectedness-reviewer-tests-delta`, commit b25d3bd76, on c96178cb7: `review_9816_delta.rs`, 8 rows. After a last tidy of the file I type-checked it but did not re-run it.
- Red at c96178cb7 and still open: `a_count_of_the_last_cut_is_not_cited_for_the_first` (F3; its assertion was added in the tidy, over output I had seen) and `a_count_written_the_other_way_round_is_heard` (N1).
- Red at c96178cb7, expected green once merged: `a_member_already_counted_is_not_counted_again`, `a_change_found_earlier_does_not_write_over_a_formula`, `a_count_through_a_copy`. The second needs the new `edit(&doc)` signature.
- Worth keeping for d52663afc: `a_count_said_to_fall_through_what_is_built_on_it` and `a_break_answered_then_taken_away`.
