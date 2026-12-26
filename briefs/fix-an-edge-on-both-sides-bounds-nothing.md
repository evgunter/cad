# Fixes for PR 11362, from its review

The report is `briefs/reports/review-pr-11362.md`; read it in full. Its rows are commit
`8482e5514fe` on `scalar/review-an-edge-on-both-sides-bounds-nothing`; `1766d11f52a` holds its probe and
mutants. Verdict: not mergeable as it is. No turned face newly passes, but sound bodies that main
builds are refused, and those have to build here.

1. **Finding 1 and 3, the blocker.** The bodies in the reviewer's row, and the class that it names
   (turns equal at the two poles and above one, with a hole or without), build, and each turned
   one is refused. The reviewer ran one mend (its mutant 15): `untold` refuses only where each pole
   is passed once, and `one_bit` skips `one_outline` where they are passed more often. **Check its
   argument by hand before you take it**: which bit gives which winding, on the face and on its
   complement, for two turns and for three, with a tie at a pole and without. Say in your report
   whether what refuses the turned face is then a certificate or an agreement among points, and
   what a face would look like that fools the points. If a count can certify it as simply, take
   that.
2. **The P1 row that the PR filed for this shape** closes with the PR if its shape builds;
   delete the row then, since it was never on main, and correct whatever cites it.
3. **Finding 2: the count is of corners, and not of passes.** The docs of `turns` and `one_bit` and
   the PR body say what is true. If the mend can count corners and stay right on sound bodies, that
   is better than a doc that explains why it does not. The reviewer's row
   `a_drilled_ball_notched_at_a_pole_is_told_from_its_turn` comes in.
4. **Style Q7 and Q2 go with these**: `untold`, `one_each`, `turns` and the end of `one_bit` are four
   tests on one small table of cases. One `match` that names each case and what tells its bit
   would have shown finding 1, and would replace the long argument.
5. **Finding 4 and the survivors of the brief's mutants**: a row for each guard that you keep (`wound
   != owed`, both poles inside, a pole inside, the seam's pieces counted, `told`), or the guard
   goes. `a_hole_tied_to_a_pole_is_a_hole` says that it breaks on something on which it does not.
6. **Finding 5**: with the cases in one `match`, a corner counted near a pole cannot skip the check. Say
   how it ends.
7. **Finding 6** is older than the PR: a line with its two bodies on
   `check-7s-negative-volume-at-the-walk-is-pinned-by-no-row`, and no code.
8. **`BothPoles`' sentence** fits every case that still ends there. The other style findings: fix; for
   the two marked unsure, a line in the report is enough.
9. **The body**: compare with **main**, and not only with the parent of PR 11204. State what main builds
   that this refuses, which should then be nothing, by the reviewer's generator (seeds 1, 2, 5, and
   two of your own). "400 random: balls, lemons, apples, cones" says which of them were Booleans.

Then main is merged again if it moved in a file of the PR. On the final head: the rows, the fast
sets of `topo` and `sweep`, the slow rows that you ran before, three ε for the rows, gates and clippy.
What you ran on the old head for an untouched part need not run again; say which that is. This
review was of the old head and the mend changes the rule, so **a second reviewer reads the delta**:
push the code as soon as the rows are green, and tell the orchestrator, before the long runs.
