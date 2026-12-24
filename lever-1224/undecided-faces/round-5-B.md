# Designer B, round 5: final position

**I recommend the middle rule as stated here, and I move to it from "asked once".** A later operation reads and closes whole runs, and merges a run only where every edge inside it has a face that the operation made or changed. It never merges a run in part. I ran nothing new this round; the figures are the other two designers'.

**The argument that decides it.** The rule removes nearly all the dependence on build order that asking again can remove (360 of 6,000 against 340, where asking once leaves 1,768), and it merges no two faces that the operation left alone (0 against 448). In round 4 I treated those as a trade. This rule shows they are not one.

**My answer to the middle rule, on both of my arguments:**
- **"The middle does not exist."** That was true of my own wording, where one changed face carried its whole run (445 untouched merges). It is not true of this rule. A run holding an untouched pair stays whole, so nothing is swept in and nothing is taken in part. I withdraw the claim.
- **Meeting the ε edge again.** My objection was that a pair nothing touched is read again in every later operation and frame, so rounding, placement or a distant edit can merge and rename it. Under this rule such a pair is never merged. A pair with a trimmed face is asked again, but its extent is new, so that is a new question and not a re-reading. The objection does not reach this rule.
- **What is left of it.** The reading of an untouched pair still decides how far a run extends, so rounding there can decide whether a run of *changed* faces merges. That affects only faces the operation already changed. It is less neat, not wrong.

**The half-bars** give 6 and 6 under it: the narrow bar trims both tops.

**Costs I accept.**
- A point can move 1.62ε over two operations, against 1.38ε when asked once. PR 8544 bounds each operation, and the drift row holds the rest.
- An unheld crown with one end cut off stays divided where the same shape drawn directly is one face. That is valid and less neat.

**Could I sign the other two as final states?**
- **Asked once:** yes. It is sound, simplest and moves least; it loses on build order (7 faces and 6 on the half-bars).
- **Asked again, of every run with a changed face:** yes as a sound state, with records compared at rest, but I would not choose it. My ε-edge objection stands against it unanswered: 448 merges of faces the operation did not cut, each a rename that a distant edit or a change of frame can bring.

**The sentence for `docs/DESIGN.md`** (mine changes; I take the one written for this rule):
> How a finished body's boundary is divided into faces is what its author drew, less what an operation showed to be one surface among the faces it made or changed. Every division right to within ε describes the same solid, so none is a defect.

- "The unique complex" gives way for faces.
- `[intrinsic.absolute]` stands, read as "a verdict is about the extent it was read over".
- `[intrinsic.contingent]` stands as an aim that this rule meets nearly as well as any rule here can.

**Unchecked, as before:** that every operation's lineage names the faces it changed (if one cannot, treat all its faces as changed, which is still sound), and curved faces.

**Confidence:** likely. Records at rest: likely, near sure.
