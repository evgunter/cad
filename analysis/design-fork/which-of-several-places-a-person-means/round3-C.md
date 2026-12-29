# Round 3, designer C

**What I changed:** I go back to the sight as what is stored, and a plane becomes a means of proof (point 3). My round 2 reason for leaving it was that following a touch has to prove a zero margin along the way. That is wrong: the zero margin need only be judged at the two ends (point 2). Without it, a side's silent moves weigh more than a sight's refusals.

## 1. Covariance
**A is right for the rods and not in general.** The plane through both rods' axes is a mirror of everything cited, named end caps included, and it swaps the corners. So any side built there rests on a turn sense. But a name says only what *meets* at the place (NS3), and not all that the cited things could tell. A cross hole's start cap does tell its two mouths apart, covariantly, and the corners may tie all the same. What such a side then rests on is a drawn direction that the body doesn't show.
- **`[determinism.equivariance]`** allows a written residual only where equivariance is impossible. Here it is possible: mirror the part and its sight, and the answer is mirrored. So the clause speaks against a stored hand, for the rods.
- **90° retyped as 270°, a rod drawn from its other end, a hole drilled from the other side:** the body is the same and a side is on the other corner. A report does not mend that. The fillet has moved, a run without an earlier evaluation says nothing, and PR 12283 was agreed so that this refuses. I withdraw my report as a cure.

## 2. The proof at a touch
B's equations settle it. "On surface g, with the two normals parallel" is regular at an ordinary touch, and it still has a solution when the surfaces come slightly apart. So **along the way the place is that point, and whether the surfaces touch there is judged at the ends only.** Nothing of size ε is asked in between, and stretches are as long as the geometry allows. W2 has the same split: joints and crossings are "judged at the end only". For rods it is closed form, one radius from where the axes meet. I agree with A that equal verdicts at the two ends alone prove nothing. A's test, no verdict flipping on the way, is sufficient but asks more than is needed.

## 3. The combination
**Any two planes agree, on one condition: the place lasts all the way.** Say that the place moves continuously and never meets plane P or plane Q. Then it ends on the side of each on which it began, so both name it. If it may cease on the way and another appear, P and Q can name different ones, and a plane alone proves nothing. So the rule must be stated about the place, and never about a plane:
- *Rule:* the pick means the place that this one becomes. *Means:* show that it lasts (point 2, or W2's containment at a crossing), and that it is apart from the others (any plane that no place meets).
- **The plane needs no meaning.** It may be built with a hand, since the hand is used at both ends and cancels. It may be the plane midway between two places, changed from stretch to stretch. So "no plane is found" goes as a case.
- An edge or a face is shown apart in the same way. That its pieces correspond is the heavy part (B), and refuses until built.

**Silent moves of a side:** gone, all of them. What is left is C's residual: values that go round a point where places meet, where the straight way is not the person's. None of us found an everyday part with it.
**Needless refusals at a touch:** gone, on paper. What still refuses:

| Edit | Fair? |
|---|---|
| angle 90° to 270°, or -10° to 350°, in one step | Yes for the first: "the same corner" has two honest meanings there. Hardly for the second. One click keeps it |
| a feature that moves the cited things, inserted before them | Mostly: the place is not where it was shown. One that moves nothing refuses nothing |
| an input re-pointed, with other values | Yes |
| members built from the index | No. It is a gap: a split inside the binder is the way |
| a loaded document, or a script run afresh | No refusal. A document carries the sight; a script picks at the values that it has just written |
| a tolerance run | None in an ordinary range, but each sample costs a way, or one proof over the box |

**Cost beside a side.** Both need the places as made, the click, one `Reference`, and the refusal's words. A side adds built planes, offers with their order, and the chip. A sight adds a run of the cited things at old values, and the proof. The proof is the larger piece, and it can come in stages: first it resolves where no cited value has changed, or where the place has a closed form, and refuses otherwise. Each later proof turns a refusal into an answer, and never changes an answer.

## 4. What a reviewer reads
Little weight. A *script* should say `select_where(corner, above(face, 1 mm))`, asked of each place and answered at that run: readable, and as PR 286 has it. Only the *saved document* holds the point and the values, as it will for a sketch. Its reader sees "one of 2 places where Rod A meets Rod B", and the place lit. A side reads better there, but B says itself that few will foresee which edits flip it.

## Which is easier to change into the other
The sight.
- **Sight to side:** the place is known, so any plane gives its half. Every document converts by computation, and the code loses the proof and gains the offers.
- **Side to sight:** it converts just as mechanically, but a side that has already gone over in silence converts to the wrong corner, and nothing shows it.

## The trial that would settle it
On the 28 tied corners, compute the places as made. Then change each cited value alone, by ±10% and ±50%, and make each reversal (half turn, drawn from the other end, drilled from the other side). Count, among edits after which the corner still exists: sights refused, and sides (B's first offer) that moved in silence. Only the cited surfaces are needed, not the kernel's boolean.
- **Sight,** if under about 1 in 20 of the size changes refuse and any reversal moves a side.
- **Side,** if more than about 1 in 5 refuse, or if no reversal moves a side.
- In between, the sight, since it is the easier one to leave. The two limits are my judgement.

## Closing
- **Answer:** a click on a tied place stores the name and what was shown, a point of the place and the values that the cited things had. The reference means the place that this one becomes on the straight way to today's values, and refuses where that is not proved. A plane may serve in the proof and is never stored.
- **Argument:** a side has everyday edits that leave the body as it was and move the selection in silence. A followed place has none that we found, and with the touch judged at the ends only, its proof no longer fails on the rods.
- **Confidence:** likely. Sure that a stored side can move in silence, and that two planes agree only while the place lasts. Likely on the proof for corners, on paper only; unsure for edges and faces.
- **Framing:** accepted, with the corrections agreed by all.
- **Ratified text:**
  - `names/README.md` N2, for "A tie is repaired in the recipe …": "**A reference says which place of a tie it means by what the person was shown**: a point of the place, and the values that the cited things had. It means the place that this one becomes as those values go to today's, and refuses where that is not proved; it never moves to another place. The current means: the way is a straight line (DESIGN `[sketches.drawing]`), the place is shown to last along it and to stay apart from the others, and whether two surfaces touch there is judged at its ends. Only an act of a person or a script writes it. A candidate's number is never kept, since it is storage order. A feature that tells the places apart settles a tie too. A bare tied name is `Ambiguous`." The *Not yet* on a short step goes when this is built. N5's repair for `Ambiguous`: "pick the place, `Rebind`, or a discriminator".
  - N2, "a filter takes a tied name whole or not at all", and SELECT-DESIGN §2 (GS-Q4): "A tied name is asked of each of its places, and each that matches is a pick of its own."
  - SELECT-DESIGN §4: "A GUI's selection is the value a recipe stores, a list of references: a name, and what was shown where the name ties."
  - DESIGN `[sketches.drawing]`, last sentence: "A document stores what could be computed only as such a witness, where nothing else says which of several answers its author accepted: today a drawing, and a pick of a tied place."
