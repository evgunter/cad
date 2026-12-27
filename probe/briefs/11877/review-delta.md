You reviewed PR 11877 at c0d6db2a8b976365fb794401e9bb19bd9333e97b (your branch `review/true-arcs-a`, 5697f7e7b13). This is the DELTA review of its fix pass, at the FROZEN HEAD 5c43756ba3bef7b38d25babd8b83d7880413fdfd. The decisions on the findings are the first section of `probe/briefs/11877/findings.md` at 9b3b8432f783e3e6395a66cab1dc3a8b35404ac8: read that section and stop there. Your first brief still says how to work and what a finding looks like.

The delta is what the branch itself changed since the head that you reviewed, main's merges left out. Read the PR's new body too. Both are hypotheses.

## Claims to falsify

1. **The horn is read right.** Two edges of a face along one ray, tangent and bending apart, are ordered by `link::tied`. Your horn families again, by volume, by names and by the loops' oracle at each arc. Look for bends that tie as well (two arcs of one radius that touch, a line against an inflexion of a spline), for a horn at each of three passes, and for a horn whose two edges are at two vertices. A bend that does not read refuses, and never picks a side.
2. **No crossing along a horn's own ray builds wrongly.** It is `Unplaced` and refuses `SelfTouchUnread` only where it survives. Is there one that is dropped and should not have been, or one that survives under another answer?
3. **`SelfTouchUnread` costs no right answer of main**, and no pair goes on with the corners once a face that it asked did not read. At `f64` as over a box.
4. **`Pinches::run` names a run only where one is.** Both ends of one arc odd, and at one of them at least the crossing that is left is of a corner that the arc's own edge bounds. Look for an odd count of another cause that satisfies this, at a point where a real run is absent. (The refusal is loud either way, so a wrong name is a MINOR.)
5. **The box rows hold what they say.** Your two boxed cases are a tracker row now, `a-box-of-a-corner-moved-within-the-band-closes-where-a-member-refuses`: is it right in what it states? Then a few boxes of your own that move a horn's edge or its corner, whole decision records against the corners, the middle and at random.
6. **The rows can fail.** Your four mutants that survived the first time, on this head, and one of your own in the horn's ordering. The author has not rerun the mutants on the frozen head.

Style: only what the fix pass itself brought in.

## How much

At most an hour and a half, reading first. Claims 1, 3 and 6 come first where you must choose. If you demonstrate a MAJOR early, send it at once and carry on.

Push your probes and the report to your own branch, nothing else. Send the report as one message, at most 80 lines: a verdict on the ladder; the findings (DEMONSTRATED or BY-INSPECTION, with a confidence); one line for each of your old findings (cured, not cured, not looked at); `## Style`; what you ran and what you only read.
