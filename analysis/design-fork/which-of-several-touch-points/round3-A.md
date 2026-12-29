# Round 3, report A
## 1. Q1: now. I move to B and C
I said that Q1 "can come later without breaking a selection of a tie". That is true and not enough. At 0,0 main's two names
differ only by the seams' loop direction, so they are no tie, Q2 lets them resolve, and people can save them. Q1 later takes
them away. Now nothing is lost by it, and a handed name does not become the one kind of touch that can be selected. Its gain
on plain rods still goes with `circle`'s second arc, and the PR should say so. All three of us now mean the same rule.
## 2. Q2: a gap, not a hole, and it can be closed
**N1 does not forbid the difference.** It says that a reorder may change "what the names that it reaches denote", and "needs
no comparison of one order with the other". But C has found a real fault in my rule: in `(A − block) ∩ B` the point still
moves in silence when the block does. I had filed that as a row. It should be closed in the rule.
**How: ask it of the cited cells as they were when they got their names.** A cut that trims A's wall passes its name on (N1),
because it is still that wall. So "A's wall" in the point's name means the wall that A's extrude made, and that wall touches
B twice, whether the block comes before, in, or after the intersect. Both of C's orders then tie. It is not too wide:

| Case | Whole surfaces (B, round 1) | Members as read (A and B, round 2) | Cells as they got their names |
|---|---|---|---|
| `(A ∩ B) − block` and `(A − block) ∩ B` | both tie | one ties, one moves in silence | both tie |
| Half rod or 100° patch, drawn so, one touch | refuses wrongly | resolves | resolves |
**Its cost.** The emitter must reach the cited cell at the node that named it, carried through placements, where today it reads
its operands only. I have not checked how far that is. It also refuses more: a rod whose far side was cut away long before
still ties there. That is right, since moving that early cut moves the point, but it makes the way through matter more.
**What would change my mind.** (a) The count that nobody has made: if ordinary parts have many such points, and not a few.
(b) That the way through in part 4 cannot be offered at the pick. (c) Ev saying that a picked corner means "the corner where
these meet", a description. Then C is right, and N2 should say so. An argument from mirrors would not: nothing else moved.
## 3. The option as Ev would read it
> Two round rods cross and touch at two corners, and a block cuts one corner off. **If you select the corner that is left, the
> kernel says that the name fits the lost corner too, and asks you to say which side you mean; so when the block is moved to the
> other side, your selection stops and says so, and does not jump across the part.** The cost is that a corner in plain view
> sometimes takes one more click to select.
## 4. The side-of-a-plane reference comes with it. I move to B
C is right that my "split, and read the half" is no step for someone whose body is already cut. The rule above also refuses
more than my last one did. So the refusal should not be built before the reference. The PR can ask both as one option ("it
refuses, and offers: the one on this side of that plane"). The details of the reference are a design row of their own, since
it serves faces and edges too. If Ev wants the tie and not the reference, I would still take the tie.
## Closing
| | Q1 | Q2 |
|---|---|---|
| A | yes, now: each operand's own cell, and the side | a tie, asked of the cited cells as they got their names, with the side-of-a-plane reference |

**What moved:** Q1 from later to now; Q2's test from the members to the cells as named; the reference from later to with it.
**Confidence:** Q1 likely; Q2 likely on the rule, unsure of its reach until counted and of its build cost.
**Sentence, N2, "Verdicts and ties"** (Q1's as in B and C; N4's as in my round 2):
> **A name that fits several places is a tie, however many of them the body still has.** It is asked of the cells that the name
> cites, each as it was when it got the name that is cited, so no other cut and no order has a part in it. It ends where the
> reference says which place it means, by the half of a split that it reads or by the side of a plane that the author made.
