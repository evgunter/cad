# Round 2, report B

**Q1: I move to A's rule** (the operand's own cell at the point, and the side). **Q2: I hold: a name that fits several places does not resolve.** I take back how I said it would be known, and I now ask that a one-step repair comes with it.

*Cell*: a vertex, edge or face of an operand, by the operand's own name. *Drawn rod*: extruded from `circle`, two walls. *Turned rod*: revolved whole, one wall.

## Q1: why I move

**A's and C's strongest argument: the operands already tell the points apart, and the name throws it away.** At 45,45 each point is inside a wall of its own, and those walls have names. I replied that `circle`'s two arcs are a convention. That does not hold against them:

- A pick of such a wall already rests on the arc (`Piece(0)`, `Piece(1)` in N1). A point that cites the wall is no weaker than the wall. If `circle` becomes one arc, both lose the word together, and the points tie. The rule needs no change for that.
- My mirror proof stands for what it covers: the walls as shapes, the caps and the directions. It says nothing against a name that cites which arc. So it proves the tie for *turned* rods and cones, and not for drawn ones.

**Fact 2 is a further reason, which neither report had.** On main the points at 0,0 are told apart by the seams' senses, which read loop directions, and in the mirror image the names change places. That is the handedness that all three of us rejected under `[determinism.equivariance]`. Citing cells reads no direction, so it removes this from touch points. (Likely: that the sense is what carries it is the lane's reading.)

**With A and not C on the side.** Without it a ring that is one face ties its two points against a plane, although the bodies lie on the same side at one and on opposite sides at the other. The side is ±1 and never in band.

**Given up:** my sentence "an edge that a drawing verb puts in by convention names no point". N2's rule on conventional vertices is enough, and a second rule about edges would be a special case.

## Q2: why I hold

**C's strongest argument: the lone point's name is true of it, has one meaning in its body, and denotes "what is left", as N1 and N4 let a shortened edge do.** Two answers:

1. **What is left of an edge is part of what was picked. The other point is not part of the point that was picked.** Ev's "a shortened edge can keep its selection yes" is about the first. The proper comparison is a *piece* of an edge, and a piece states its ends even when it is alone (N2), so it does not carry over to another piece.
2. **C reads the name as a description, "where this face touches that one". Ev has separated the two.** On PR 11176 Ev agreed on the condition that the author picked the thing itself; for a description "the current state seems right". The answer given was that a part stores only picks, and never a description. By that, following the block to the other point is wrong.

Fact 5 makes it matter after Q1 too: two turned rods are plain lathe parts, and the selection moves at every turn tried.

**Stated so that it covers a point alone from birth.** It cannot be read off the row, as fact 6 shows, and not off the finished body, where the point is alone. It is asked of the members:

> does another point of the *cited cells*, as the operation's members hold them, get the same name?

- *Every member order:* the members are the same whatever the fold does, and a third member is not asked.
- *Cost for a touch:* the pair's touch points are a closed form, or are listed with the section for a spline. Each is tested for lying in the two cited cells. That is asked only at vertices whose faces lie on two surfaces.
- *Cost for a line crossing a face:* one more reading, all crossings of the member's whole edge with the member's whole face, kept by sense. I have not measured it.
- *One operation after another:* a later operation carries the answer with the row, so there the candidate mark does serve. It has to be set at birth, and not only where two rows were written.
- *Not covered:* a member that was itself cut before, so that it no longer holds the other place. That stays silent, and needs a *Not yet* and a row.

**Is it N2's "what a name cites bare, its entity has alone"? The same principle, and not the same rule.** That one is "read off the finished body", so a lone entity is bare by design, and a second one arriving renames it. For a point there is no stretch to state, and it can go from one place to the other in one edit with neither body holding both. So it needs its own sentence. PR 12215 supplies the half that is shared: ask it of what the name cites.

## The user with half a cross-drilled rod

- **If a Split made the half: yes, they may select the corner.** They read it from that half, and the reference says which half. That holds where the drilling came first.
- **If a block took the other half away: no**, where the twin has the same name. The refusal says "this rim meets the hole at another place too, which was cut away". Citing the hole's own arc and the rim's own piece will often tell the two apart, so that the question does not arise (likely, not run).
- **What they do instead has to be one step, and today it is not one.** Splitting changes the recipe. So Q2 should bring the reference that PR 3523 set aside: **"the one on this side of that plane"**, the plane being any flat face or sketch plane that the author made. The pick offers it, and one click accepts. It is asked again at each evaluation, even with one candidate left, refuses in band, and refuses if the side holds none or two.

This is my largest change on Q2. In round 1 I called the reference something that could wait. If the rule refuses a corner that is plainly in view, the way through must be there on the same day. Fact 6 says that few tests narrow a tie, but it does not count points alone from birth, so the real number is unknown and is larger.

## Could the question to Ev be smaller?

**Yes: Q2 alone is a coherent question, and it is the one that needs Ev**, since it reverses what PR 3523 settled. With Q1 left as on main, the moves at 0,90 and 90,0 (fact 4) and of turned rods (fact 5) become refusals. The price is that drawn rods refuse where they could have had names.

I would still ask both in one PR, numbered, Q2 first. Each stands without the other, but Q1 decides how often Q2 bites. Q1 alone is the worse half: fact 5 stays silent.

If Ev says no to Q2, C's reading is the coherent fallback. N2 should then say outright that a point's name is a description.

## Closing

- **Answer:** name a touch by each operand's own cell there and the side the bodies lie on; and a name that fits another place of the cells it cites does not resolve, with "on this side of that plane" as the one-step repair.
- **Confidence:** likely on Q1; likely on Q2's rule, unsure of its reach until points alone from birth are counted; sure that C's edge comparison does not carry over to a point.
- **What moved:** Q1 to A. In Q2 the rule holds; the candidate mark as its test is withdrawn, and the side-of-a-plane reference moves from "later" to "with it".
- **Sentences:**
  - *N2, Vertices:* A's bullet as A wrote it: "A vertex where two surfaces touch is named by the cell of each operand that holds it …", with its line for N3.
  - *N2, Verdicts and ties:* "**A name that fits several places is a tie, however many of them are left in the body.** It is asked of the cells that the name cites, as the operation's members hold them, so neither another member nor the members' order has a part in it. A tie ends only where the reference itself says which place it means: by the half of a split that it reads, by a name that cites what parted them, or by the side of a plane that the author made."
  - *N4, in place of "So an edit that moves the discriminator … their roles":* "A cut that leaves one candidate leaves it tied."
