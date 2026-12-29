# Round 2, designer C

**What I changed:** I give up the followed point and take B's sides, with one addition (a report when a side goes over to another place). Three arguments moved me:
1. **Following fails on Ev's own case.** To follow a touch, each stretch of the way must show that the surfaces still touch. That margin is zero, and an interval over a stretch encloses it only to about the stretch's width. So unless the touch is a proved identity (both radii one variable, axes that meet by construction), the stretches must be about ε wide, which is no usable number. Two rods with radii typed alike would refuse at almost any tilt.
2. **B's planes are built from what the name cites, so they move with it.** My main objection (move the rods past a fixed plane) holds for a datum and for A's faces, and not for these. Nor need the person find the plane.
3. **Following refuses on everyday edits of the recipe** (question 2), and what is stored can't be read or corrected.

*Witness* below means C's stored point and values.

## 1. Silent moves
- **A: the block that made the cut is turned end for end** over the other corner. The face that is stated now looks the other way, with the other corner beyond it. Moved past without a turn, A refuses.
- **B: the cross hole is drilled from the other side.** This is more everyday than B's half turn. A side "toward the hole's start" (seen from the shaft's axis) is tied to a direction that the author drew. Re-point the hole's sketch to the opposite face and the same body results, but the start is now at the other mouth, and the selection crosses over. By reading: it needs that the corner's name does not say the hole's direction, which I did not confirm. B's half turn is the same class: **a direction in the recipe is reversed, and the body looks the same.**
- **C: none that I can find in everyday use.** The hole above stays on its corner, since a place is still at the stored point. Reversing one rod passes through parallel, and refuses. In principle two ways round a place where solutions meet can end apart, and then the straight way is not the person's. This is C's one real advantage.

**The addition closes most of B's class.** After such a reversal the old place is still at its old point, and the selection is on another. Where the last good evaluation is at hand (N5's diagnosis reads it already), compare the two: *if the place picked before is still there, within ε, and the selection now denotes a different one, say so*: "Turning *Hole* round moved this selection to the opposite corner. ▸ keep it where it was". Keeping it states the other half.
- Nothing more is stored, no answer depends on it, and it is a report and never a refusal: the statement is true as written.
- It does not see an edit that also moves both places by more than ε, nor a script that is run afresh. That is the residual to write down.

## 2. Refusals where nothing about the corner changed

| Edit | A | B | C |
|---|---|---|---|
| a dimension changed | when the face passes the corner or its twin | no, while the touch lasts | often at a touch (argument 1); an angle retyped from -10° to 350° goes through parallel, though the body is the same |
| a member added to the union | if it covers or merges the stated face | no: the planes read only cited things | no |
| an input re-pointed | if the face is stranded | only if the plane's own source is | if the new one is elsewhere, or its values are new |
| a feature inserted before the cited things | if it takes the face | if it replaces what the plane reads | if it moves them: its values are not in the witness, so no place is at the point |
| a pattern's count changed | no | no | members built from the index refuse, all but the one picked |
| a tolerance run | near the face | no, unless a plane comes within ε of a place | argument 1, at every sample |
| **the block deleted** | **yes** | no | no |

A's last row is the case that Ev named: its natural statement cites the block, so it dies with the block, just when the corner is least in doubt.

## 3. One place left: from click to fillet
- **A:** click, press an offer, confirm the fillet. One extra press. Words: "beyond the block's top face". Easy, but it breaks as above.
- **B:** click, confirm. No extra press. Words: "above the plane through rod A's axis and rod B's end", with the plane drawn and the lost corner as a ghost. They need not be understood to go on, since the highlighted corner is the one clicked.
- **C:** click, confirm. No extra press and no words.
- **Where nothing separates the places,** A and B need a datum: a tool, a placement and a confirmation, then the side. C needs nothing. With planes that can be built, I expect this to be rare, but nobody has counted it.

## 4. What can be read and corrected
- **A and B:** panel and script say the same thing: `corner.on(plane, above)`. A wrong statement shows as the wrong drawn plane or half before the tool commits, and is corrected by the other half or another offer.
- **C:** the panel can show the corner lit, and the script a point and a list of old values. A wrong one shows only as a wrong corner, and the only correction is to pick again. A reviewer of a script can't judge it.

## 5. What the kernel chooses
- **A:** nothing. It lists a set.
- **B:** the first offer. Every offer denotes the same place *today*, but they part under later edits, so the choice does matter. It is still no pick in the sense of `[intrinsic.contingent]`, on two conditions: the order reads only what the author wrote (B's does: cited things, then drawn before built, then fewer, then the order of authoring), and the statement is on screen before it is stored. After that the document holds it, and no evaluation chooses again. B's rule that a script is filled in with nothing is needed for the same reason.
- **C:** the point decides nothing. The straight way does, and is nobody's choice; W2 accepts it for sketches because nothing else is there.
- **One change to B's order:** among built planes, put one whose half does not turn on a drawn direction (toward a named end cap that the shaft has at one end only, say) before one that does.

## 6. One final state
**B, with A inside it.** A's stored form is B's with fewer planes: a face of the read body, or a datum. Those stay as offers, *after* planes of cited things, since a cut's face goes with the cut. Taken from A: all places lit, the cut that took one named, and "no offer" said plainly. From C: the report in question 1, and the click as the only act needed.

**The witness is not stored beside the sides.** Two statements of which place is meant could disagree, and one would have to win (`[one-way]`).

**Stages:** first sides on planes that the document already holds, and the refusal's words; then built planes and the filled-in offer; then the report. Each is a part of the final state. If a count finds many ties that no plane tells apart, a witness *in place of* a side for those is a later question.

**In script,** a filter that matches one place of a tie should return the name with the offers that hold it. Then the script need not know the planes beforehand. It still writes the side itself.

## 7. C's cost in certainty
Two things must be proved on every stretch: the picked place still exists, and it stays apart from the others. For a crossing, W2's containment gives both. For a touch it cannot, as the Jacobian is singular there, and existence is the zero margin of argument 1.

**A way that needs less:** drop existence on the way, judge it at the two ends only, and follow just the *order* of the places: some quantity that separates them must keep its sign. For two rods that is the direction square to both axes, which must not vanish. It is cheap and well-conditioned. But that quantity is the normal of B's plane through A's axis and B's direction. So the affordable form of following is B's side, followed. It adds the refusal at a reversal, which the report gives without a way.

## Closing
- **Answer:** B's: a selection whose name fits several places also states which side of a plane its place is on, a plane that the author made or that is built from what the name cites; a click fills it in and shows it, a script writes it. Added: when an edit takes the selection to another place while the old one still stands where it was, the kernel says so and offers to keep it.
- **Argument:** such a plane moves with the things that made the place, so no cut and no new twin bears on it; it can be read and corrected; and a followed point can't be proved at a touch, the very case that raised the question.
- **Confidence:** likely on the whole (it was likely on C). Sure that A's faces must not come first. Likely on argument 1, which is reasoning and was not run. Unsure how often no plane is found.
- **What would change my mind:** the 28 tied corners, run through B's offers. If many get none, or a first offer that a person finds senseless, the witness returns for those.
- **Framing:** accepted, with B's correction that the tie has to be met at the click. I withdraw "a missing kind of statement, the witness".
- **Ratified text:** B's four changes as B wrote them, in place of all of mine, DESIGN `[sketches.drawing]` included, which stays as it is. Two additions:
  - N2, after B's "stores none unasked": "It offers first the planes that read only what the name cites, since no later cut can take those away."
  - N5, "Offers, tombstones and repair": "**A side that goes over to another place is reported.** Where the place that a selection denoted in the last good evaluation still stands and the selection now denotes another, resolving says so and offers the side that keeps it. It is a report: the statement is true as written, and nothing is rebound. It does not hear an edit that moved the places as well."
