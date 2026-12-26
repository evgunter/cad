# Round 2, designer B

## 1. What moved me, and what did not

**Moved: the smooth edge must open, and by a strip along its normal.** Two arguments did it, neither of which I had answered.

- *My "cut a window" recourse fails on the second part.* For the all-rounded block the window is the top's own outline (52 × 32). For the box with rounded uprights opened at a side, the hole is `(W − 2R) × (H − 2t)`: its top and bottom are flat rims, so the outline to cut moves with `t`. That is the objection to "opening is a subtract" that I had said did not apply at smooth edges. My other recourse (open the rounds too) makes a different part.
- *A's point that the discriminator already exists.* A smooth edge is a kind the body already holds (`EdgeDescription::TangentIntersection`, C7), decided by a verdict with a band that refuses. So the strip is not chosen by an angle picked in shell. I had called every smooth/creased switch ad hoc; that was too broad.

**Moved: A's correction that a plane cut cannot flatten a narrowing square rim at the drawn height.** It is right (the inner edge is already below the face), and it strengthens the case for flat rims at creases.

**Not moved by C's "wall is the part of the body within `t` along the face's normals".** It is the best one-sentence definition on the table; I grant that it is continuous, never refuses for a wall that does not arrive, and is the stricter generalisation of the closed shell (it carries no surface past its face). I still rank it second, on these grounds, which C's report does not answer:

- **A small narrowing draft gets a rim that is nearly flat and is not.** At 5° the inner edge dips 0.17 at `t` = 2. No flat face exists at the drawn height to seat or mate a lid on, and it cannot be recovered without redrawing the part taller (A's point, which C also concedes).
- **The same 5° gives two kinds of rim by direction.** This is the asymmetry of the pre-#10226 proposal. C's reframing (a wall is in the body) answers "why does shell cut", not "why does a user see flat one way and dipped the other".
- **Every trouble of square ends stays, on the narrowing half**: four-surface corners (no second shell), steps, rational end patches, and an end that is part flat and part square along one edge, with a band refusal at the point where the lean passes zero.

**Arguments of mine that neither report answered:**
- A square end has no canonical corner because the boundary normal jumps there. (C's corner table is a choice too: "higher end wins" at convex, "lower" at re-entrant.)
- An opened shell is the limit of a lid thinned to nothing only under the flat rim.

**An error in A's text, which matters for the wording.** A says a smooth pair "do not meet again... with one normal it is impossible". That is false where the kept face is flat and the opened one is the round: the wall's moved plane runs up into the round (at `R` = 4, `t` = 2 it meets it 3.46 above the edge, and the meeting tends to the edge as `t` → 0). A's own table gives the strip there (flat rim at height 26), which I agree with, but the sentence must rest on the edge being smooth, not on "they never meet".

## 2. The rounded block, and the box opened at a side

**They must open.** A refusal with a recourse is not good enough, for the reason in section 1.

**Does it follow from one sentence?** From this one, which also covers the closed shell:

> An edge moves with its two faces. Where they meet at a crease, it is found again where the two moved surfaces meet. Where they meet smoothly, it moves along their shared normal by each face's distance, and where those distances differ, the strip of normals between its two places bounds the hollow.

In the closed shell both distances are `t`, so the strip has no width. I count this as one rule with two edge kinds that the body already distinguishes, not as an ad-hoc second rule. But it is honestly a discontinuity at tangency, and Ev should be told so in those words: an exactly smooth edge gives a strip `t` high; the same edge a hair off smooth gives a wide rim, a lip, or a refusal. It is the kernel's usual form for such a thing (a verdict, a band that refuses, a lint for a tangency that holds only at today's values), and C's rule is the only one offered that avoids it.

Results: the block gets a 52 × 32 hole with sides 2 high. The side-opened box gets strips at the two rounds and flat rims 2 wide at top and bottom, with three-surface corners at `(R, 0, H − t)` and `(R, t, H − t)` (worked by hand).

## 3. The mouth that narrows

- **Small leans (drafts of 1° to 15°, a drafted boss from inside, a reducer's end):** the person expects a flat face at the drawn height. A square end loses the seating face. Flat is right here, and C is wrong here.
- **A 45° chamfer round the top:** flat gives a rim 1.41`t` wide in the top plane, as every other system does. Square gives a rim at 45° whose outer edge is a ridge. Flat is still what is expected.
- **Where flat stops being expected:** when the rim passes about 2`t`, which is a crease under about 30° with the opened face. Below that it is a feather, and a person would rather have the square end. Flat is defensible to about 20° (2.9`t`) and poor beyond.
- **Where square stops being expected:** at any small lean. It only becomes the natural answer when the crease is shallow.

So the two rules are each wrong on one end of the narrowing range. That is the real content of "no good answers".

## 4. Near tangency, under my answer

Rim widths in units of `t`; "round" is a kept round of radius 5`t` beside a flat opened face.

| crease | flat neighbour | round, `R` = 5`t` |
|---|---|---|
| exactly smooth | strip `t` high | strip `t` high |
| 1° | rim 57 wide: a body only if the face is that wide, else a refusal | refusal |
| 5° | rim 11.5 | refusal |
| 20° | rim 2.9 | refusal |
| 40° | rim 1.56 | body, rim 2.06 |

- The round reaches the face only from 36.9° up (`cos a ≤ 1 − t/R`).
- Between "smooth" and the first body there is always a refusal for a flat opened face, so two different bodies are never neighbours there. For a curved opened face they can be (A's dome: a flat ring when tangent, a lip 0.218 high when 0.0001° off).
- **The refusal can be said usefully**: "the wall of ⟨face⟩ stops ⟨gap⟩ short of the opened face; it reaches it for a wall thinner than `R(1 − cos a)`" (0.06`R` at 20°), with three recourses: a thinner wall, open that face too, or make the edge smooth. A feather rim should get a lint, not a refusal.
- Under C all eight cells are bodies with a square end. That is C's strongest ground and I concede it.

## 5. A choice given to the person

It is right not to recommend it **now**, but for a narrower reason than I gave in round 1. Section 3 shows that on a narrowing mouth the geometry does not say which rim is meant, and neither rim can be made from the other by a later cut. So a choice would be legitimate intent, not a convenience. It loses today because "square" at a crease brings back the corner rules, the four-surface corners and the patches, for parts nobody has yet shown (a shallow narrowing crease that must not feather). If such parts turn up, the choice should be added as C's rule under a name, and not as #10226's. Flat with the smooth strip is the state from which that is purely additive.

## 6. Recommendation now

**I moved from "flat, and refuse at smooth edges" to A's state: flat rims at every crease, and a strip along the shared normal at a smooth edge.** Confidence: **likely**. An opened shell is the body less a hollow whose kept faces move in by `t` and whose opened faces do not move; edges move as in the sentence of section 2. I hold against square ends everywhere (**sure**) and against C as the default (**likely**; it turns on how much Ev minds a dipped rim on a narrowing draft against refusals at shallow creases beside rounds). If Ev rejects the discontinuity at tangency, the coherent fallback is C, not my round-1 refusal.

Text for O4 *Opened*, replacing my round-1 text:

> *Opened* (`shell_open`). **An opened face is a face that moves by nothing.** The hollow is made as the closed one is, with each kept face moved inward by `t` and each opened face left where it is. The shell is the body less that hollow, and never leaves the body.
>
> **An edge moves with its two faces.** Where they meet at a crease, it is found again where the moved surfaces meet, so a wall runs on to the opened face and its rim lies in that face. Where they meet smoothly, it moves along their shared normal by each face's distance; beside an opened face those differ by `t`, and the strip of normals between bounds the hollow. Whether an edge is smooth is what the body already holds for it.
>
> An edge between two opened faces bounds no wall and is gone. A kept face that meets an opened one at a crease and whose moved surface does not reach it refuses, naming both faces and the thickness at which it would reach.
>
> **One routine moves the faces of a body, each by its own distance**, and shell is its caller. Any other operation that moves or thickens faces calls the same one.

*Not yet*: the strip; mouths of several faces that share an edge; a strip along an edge that is neither straight nor a circle; two strips of different opened faces that meet at one edge.

**For the orchestrator.**
- The count A asks for (openings by crease angle on the random parts, under each rule) would settle A-state against C better than argument. Include narrowing drafts under 15°.
- I did not build anything. The dome figure is A's. The table in section 4 is computed by me.
- Token totals: not readable. Round 2 started 07:22 UTC and ended 07:27 UTC, 2026-12-26.
