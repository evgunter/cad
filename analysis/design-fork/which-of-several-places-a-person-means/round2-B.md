# Designer B, round 2
**What I changed, and on what argument.** I hold sides of planes built from what the name cites. Four things change:
1. **An edit that swaps the places is now reported.** C is right that my half turn is silent. The report costs no stored state (question 1).
2. **A script's own atom becomes the side** (from C): `select_where(corner, above(face, 1 mm))` that fits one place of a tie returns that place, with
   that plane slid by 1 mm as its side. Those are the script's words, so nothing is chosen for it, and the refusal I had there was needless.
3. **The first words a person sees are C's** (question 3). The side stands beneath them.
4. **Two of my claims go.** A split does *not* change the part (A): it moves the reference off the part's own read, which a fillet and paint need. And
   C's statement *can* be read and corrected, by looking and clicking again. What cannot be read is how it will behave.

**An observation that bears on the choice.** Take a plane built from the cited things. As values move, a place can change sides only by meeting the
plane, or by the plane ceasing to exist. So wherever neither happens on the way, **B's answer is C's answer**, with nothing followed and no values
stored. They differ only where the way passes such an event (for the rods: B passing parallel to A). There C refuses, and B answers.
## 1. Silent moves
| | Simplest edit after which the selection is on the other place, unsaid |
|---|---|
| A | The cutting block is turned end for end, or replaced by its mirror image over the other corner. Its face *beyond* now faces the other corner. This is close to the very edit that started this ("move the block to the other side"), and it is A's *only* offer in Ev's case |
| B | Rod B's angle is typed from 90° to 270°. The solid is the same, but B's end is on the other side, so "above" is the other corner. The block, wherever it goes, cannot do it, since no first-rank plane reads it. A person who takes an offer that reads the block has A's row |
| C | I found none on ordinary parts. The two ways of moving the values must end on different places without the places meeting on the straight one. For rods they do not, since the line through the two touches is fixed by the two axes |

**C is the best of the three here.** B's remaining case needs a cited thing to turn over. Where the plane faces *toward a thing* (toward this mouth of the
hole), the corner goes with that thing, which is what was said. Only a plane whose side comes from a turn sense (both rods' axes) really swaps.
**The report:** at an edit, the selection's new place is read against the plane *as it was before*. If it is not on the stated side there, the edit
says "this edit turned rod B over: the selection is now on the other corner". It changes no answer, so an answer stays a function of the document.
It can speak where a whole assembly was moved and nothing is wrong. An edit with no earlier evaluation (a loaded file) says nothing.
## 2. Refusals that look needless
| Edit | A | B | C |
|---|---|---|---|
| a dimension of the block | refuses if the face passes the corner or goes | holds | holds |
| a dimension of a cited thing | holds while the face separates | holds while the plane does | holds, unless the way passes a meeting that neither end has |
| the block deleted, the corner still there | **refuses** | holds | holds |
| a member added to the union | holds, unless it covers or merges the face | holds | holds |
| an input re-pointed | the name goes, in all three | same | same. If the name survives, a value that the sight lacks can put no place at the point: refuses |
| a feature before the cited things | holds | holds if it leaves the face or axis that the plane reads | holds if the place at the *old* values is still at the point |
| a pattern's count | holds | holds; a plane on a member that left refuses, as its name does | a tied thing *built* per member refuses on every member but one |
| a tolerance run | one sign a sample | one sign a sample | one way followed for each sample, each able to refuse |

C's objection to sides, "move the rods 3 up past a fixed P", is right of a fixed plane. It is why planes that read only the cited things come first.
## 3. One place left in view, to the finished fillet (of a tied edge, the tool open)
- **A: 3 presses.** Click; a refusal; choose "beyond the block's top face"; OK. The words are plain, the plainest of the three. But the person is
  stopped, and must choose. With both places there and no face between: a datum has to be made first, which is several more.
- **B: 2 presses.** Click; the corner lights, its lost twin is a ghost: "this one, not the one that Block 1 cut away"; OK. Nothing has to be understood
  to go on. "Above the plane through rod A's axis and rod B's end" is there to be read, and is harder to read than A's.
- **C: 2 presses**, the same picture, and no second line at all. On this question alone C is best, and B equals it in presses.
## 4. Read and correct
- **A, B:** the panel shows the plane and the half in words, and draws the plane. A script reads `corner.on(plane, above)`, which is
  reviewable in a diff. A wrong one is seen as a plane that has nothing to do with what was meant, and another offer is one press.
- **C:** the panel shows the place, and how far it has been followed. A script holds a point and a list of old values. Today's place can be checked by
  eye; what tomorrow's edit will do cannot, nor can a reviewer tell a right sight from a wrong one without running it.
## 5. What the kernel chooses
- **A: nothing.** The person chooses from a set. This is its real merit.
- **B: the first offer.** Today's answer does not turn on it, since every offer holds the picked place alone. A later edit's answer can. It is no
  breach of `[intrinsic.contingent]`, since the order reads only what the author made and nothing contingent, and the statement is shown and stored
  before anything uses it. But a person who does not read the line has accepted a proposal unread. That is the price of the press saved. If Ev
  minds it, the change is to ask, with nothing else in the design touched.
- **C: the point does not matter** (any point of the place gives one answer). The straight way is a convention, fixed in the design and the same for all.
## 6. Together, or in stages
**One final state: the statement is a side, and the click makes it.** From A it takes the block's own face as a later offer, for whoever wants that, and
the set in the refusal. From C it takes the click as the act, the words, the ghost and the script's per-place question. A and B are one design that
differs in *which planes are offered* and in *who takes the first*, so nothing is lost by choosing B's wider set.
**B and C must not both be stored as rivals**: two answers to "which" could disagree. There is one coherent union, as a later stage: keep the
values beside the sides, and refuse where a side was not held all along the straight way. It would turn the half turn into a refusal. It would also bring back C's
refusals in question 2, and the report above gives most of the benefit. So I would not build it now, and it can be added without changing what a side means.
## 7. C's cost in certainty
C calls a touch a double root that a regular Jacobian cannot prove. **That is overstated, and there is a way that needs less** (likely; on paper only). A touch
of surfaces f = 0 and g = 0 is a critical point of f on g = 0. "g = 0, and ∇f = λ∇g" is four equations in four unknowns, and it is regular at an ordinary touch, so
it can be followed as W2 follows a sketch. What is left is that f is zero there, all along the way. It is no root to find but a coincidence to decide,
with the margin that glued the touch in the first place. For two rods it is closed form: where the axes meet, one radius to either side.
What must still be proved: that the coincidence holds all along (two equal radii typed apart stay equal on a straight way if they
start and end equal), that the place meets no other, and, for edges and faces, that the *pieces* correspond, which is a statement about topology at every
value on the way. That last is the heavy part. **The way that needs least is B's plane**: one sign instead of a followed root.
## Closing
- **Answer:** a selection whose name fits several places also states which side of a plane its place is on, the plane being built first from the things
  that the name cites. The click writes it and shows it, a script writes it, and an edit that turns the plane over says so.
- **Argument:** a side of a plane built from the cited things gives the followed place's answer wherever the way is uneventful, by one sign,
  readable, and with no old values stored; no cut can move it, which a face of the cut (A) cannot say.
- **Confidence:** likely, over both; sure that planes of the cited things go before faces of the cut. C is the better answer if "never on the other place without a refusal"
  is to be absolute and its needless refusals are accepted. What would change my mind: a trial on the 28 tied corners where the first rank is often empty.
- **Framing:** accepted, corrected as in round 1, and by A: a split leaves the part alone, and what it lacks is a reference in the part's own read.
- **Ratified text: yes.**
  - `names/README.md` N2, the last bullet: "**A tie is settled by saying where.** A reference may state, beside the name, which side of a plane its place is
    on, for as many planes as it takes. It means the one place, of those that the name fits as they were made, that lies wholly on all of those sides, and refuses where
    there is none, or several, or the body no longer has it, or a side is in the band. The planes are poses of the document. Those that are proposed tell the
    places apart, and read the things that the name cites before anything else, so that a later cut does not bear on them; none is stored that was not shown.
    An edit that puts the reference on another place by turning a plane over reports it. A feature that tells the places apart settles a tie too, and so
    does a `Rebind`. There is no choice by number, because a candidate's number is storage order and nothing the author wrote."
    The bullet above it: "Today that is a read of one half of a split, or a side that the reference states".
  - N5, repair of `Ambiguous`: "state a side, `Rebind`, or a discriminator".
  - `docs/SELECT-DESIGN.md` §2 (GS-Q4), added: "Where a stated distance from a plane fits exactly one place of a tie, the answer is that place, and keeps the plane as its side."
  - `docs/SELECT-DESIGN.md` §4: "… a list of references: each a `StableName`, with the sides that say which place is meant where the name fits several."
    `docs/DESIGN.md` `[operations]`, "Selections": "by `StableName`, and where that fits several places by the side of a plane".
