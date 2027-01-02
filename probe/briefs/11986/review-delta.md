# PR 11986, the delta: the fix pass, by its reviewer

You reviewed PR 11986 at 2798550e8d1. The fix pass is in, with main 08cc072b764, and the new FROZEN HEAD is 386c21dccb99d907044afd5eca64882d28cc9cf6. What became of each finding: `git show 1edd0454d0c:probe/briefs/11986/findings.md`, its table. The PR's body is rewritten whole (`gh api repos/evgunter/cad/pulls/11986`): a hypothesis, like this brief.

What the fix pass changed, without main's part: `M=$(git merge-base <head> origin/main); T=$(git merge-tree --write-tree 2798550e8d1 $M | head -1); git diff $T <head>`.

## Claims to falsify

1. **M1 is cured, in the join and in the fate cut.** Your two poses build, in the join's order and in others. Main's points are asked first and alone (the chords' middles), so no answer of main's is lost by a point that main doesn't read. Run your own `touch` table again on head and merge base (the author reports 840 documents: 1,260 refusals on main, 240 here, none lost). Draw some of your own beyond it: a polygon that mixes chords and arcs; touches on some segments alone; a middle in band beside second points that decide.
2. **The order of the three questions is right over a box.** The next question is asked only where every point of the one before is decided to be on the run. Can a box stop at a question that a member goes past, or the other way, and say a side that the member doesn't? At `Interval` and at `Sym<Interval>`.
3. **m1**: the unit row goes red where the points past the middle are asked beside the middles, in their place, or not at all. Plant each.
4. **Q1**: one list says which points are asked and in which order. The list, `ring_edge_points` and the fate cut's two points: do they still say one rule in three ways?
5. **Main's merge in `carried_arc`.** Main changed `carried_chord_spec` meanwhile (nodes, joints, the line of a screw's wall), and the arc's reading was cut out of the new one. Is anything lost or asked twice, and does a later join of the same segment read the same arc where the component meets itself at a node? `plane_cone_refused` too: does a segment that main refuses there reach `point_to_come`, and what does it get?
6. **The seven `P ∖ L`** go from `RingHomingAmbiguous` to `PinchCornerCrossed`. Is that the truth about those bodies, or a second fault behind the first?

The style lane (`docs/prompts/reviewer-style-lane.md`) covers the changed lines: Q1, Q2 and Q5 above all.

As before: your own worktree and target, every cargo command under the lane's lock, push nothing, comment nowhere, start no agents. No whole suites: they ran hosted. A MAJOR goes to your dispatcher at once.

## Report

At most 80 lines: the verdict (APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS); each claim with what you ran; new findings as MAJOR, MINOR or NOTE with a confidence; `## Style`; what you only read.
