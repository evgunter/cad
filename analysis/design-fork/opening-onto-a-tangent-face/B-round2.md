# Designer B, round 2

## Recommendation now

I move to the other designer's rule, with two additions of mine that it does not contradict.

**A kept face G's wall ends in the opened face F's surface where its inner surface G′ meets that surface near the edge at an angle of at least a\*, both at the edge and at the rim's inner edge; everywhere else it ends square, along G's normals at the edge.** The constant (`sin a* = 1/3` today) is the current means of the principle "a wall does not end in a wedge sharper than a\*".

I measured nothing this round; the checks below are by hand.

My additions:
1. **"F's surface", not "F".** At a re-entrant crease the first kind of end lies on F's surface beyond the edge, under G. The same angle test applies there, so the other report's `unsure` on re-entrant edges closes. At a re-entrant 90° the two ends coincide, as that report says.
2. **The opened cavity is derived once, with opened faces at distance 0**, not by building the closed cavity and moving a face back. The other report agrees in substance ("F needs no offset"). The square end is then the offset door's answer wherever two faces across an edge move by different distances and their moved surfaces do not make a usable section.

## What moved me

- **Their premise 1, a fact I under-weighed.** Beside a round of radius R, G′ reaches F only if `R cos a ≤ R − t`. I checked the formula by hand: the flat sits `R cos a` from the axis and G′ has radius `R − t`.
  - At R = 4, t = 2, every crease under 60° has no section.
  - My rule sent every decided crease to the section, so it refused all of these. I had noted that the section disappears at a finite angle and left it as a refusal. That was wrong: these are ordinary bodies (a bar with a shallow flat), and the square end is plainly their answer.
- **Their premise 2, measured.** A 5° crease builds a rim 11 times t wide, and 2° refuses `DescriptionUncertified`. My rule's answers just above tangency are either feathers or bodies that the kernel cannot certify. A rule that is total only on paper is not total.
- **Together these remove my reason for switching on the contact class.**
  - Once the square end must also serve creases, whether an edge is smooth no longer decides anything.
  - Any total rule depends on t and curvature, because whether G′ reaches F does. My objection to my own alternative 2 ("the switch would depend on t") therefore fails against every candidate, mine included.
- **Their vendor check.** Creo's help says a "normal capping surface" closes the gap at a tangent edge. That is a checked source for the square end, where I had only memory.

## My arguments: answered or not

| My argument | Status |
|---|---|
| The contact class is intrinsic and needs no constant | Answered. It is constant-free only by refusing premise 1's creases and building feathers. |
| A threshold angle is a guess (`[intrinsic.no-guess]`) | Withdrawn. The clause is about not picking where geometry is undetermined; a\* defines the result, and the band at a\* still refuses. |
| The jump belongs at a = 0, where the kernel already holds a discrete class | Partly answered. My amended rule would still jump where G′ grazes F, at a zero-angle wedge. Theirs jumps once, at a\*, between two sound bodies. |
| The crease cases that build today stay unchanged | Not a reason: cost of change is disregarded. |
| The rim is per edge; edges between opened faces vanish; the dome's upper-root tie-break is the wrong body | Agreed by both. |

**Not answered:** a\* is a new place where a decided, typeable design flips shape. Dragging a chamfer's angle through 19.5° turns a rim 3t wide into none, with a typed refusal in the band between. I accept this as the lesser cost, but Ev should see it in the PR as the rule's one discontinuity.

## Remaining difference

None on the rule. Two narrower points:

1. **Wording of the principle.** I would ratify "a wall does not end in a wedge sharper than a\*" and mark `1/3` as today's means. The other report's proposed text states the constant inside the rule. This is a drafting matter, settled by CLAUDE.md's "principle first, detail as current means".
2. **Re-entrant edges.** I say the same rule holds, with the rim on F's extended surface. They say `unsure`. One built case would settle it: the bulging cap in `shell_curved_mouth.rs`, or an L-step with a ramped riser.

## Cases where the two round-1 rules give different bodies

| Case | My round-1 rule | Their rule (now mine) |
|---|---|---|
| Flat F beside flat G at 10°, t = 0.2 | Rim on F 1.15 wide; the wall ends in a 10° feather | Square end at the edge; nothing of F left there |
| The same at 5° | Rim 2.29 wide, 5° feather | Square end |
| The same at 2° | Refuses (their measurement) | Square end |
| Flat cut on a round bar where `R cos a > R − t` (R = 1, t = 0.2, a = 20°) | Refuses: no section | Square ends at both edges; a C-shaped tube |
| Round at 45°, R = 4, t = 1.1: G′ reaches F at 12.8° | Rim about 2.2 wide, ending in a 12.8° wedge | Square end, because the inner angle is under a\* |
| An edge whose angle crosses a\* along its length | Section throughout | Square throughout |
| A crease within the band of a\* | Section | Refuses typed |
| An edge the contact reader cannot class at a = 0 | Refuses | Square end; the question is never asked |
| Bulging cap (re-entrant, about 30° at the edge) | Rim on the sphere below the junction | `unsure` in their report; under the merged rule, the same rim as mine, since both angles pass a\* |

Same body under both rules: the twelve-edge block with its top open; the side face of the block with rounded verticals; the extruded wall running into a fillet; the tangent dome; the cove; any crease of 20° or more whose inner angle also passes; several opened faces.

## For the orchestrator

- **Their premise 3 changes what closes the fillet-wall row.** Its closed shell already refuses, at the body-of-revolution door. That is a separate defect which this rule does not fix. I did not reproduce it.
- **Both reports want the rim record as a list**: strips of F plus one end face per square-ended edge. Settle that shape now; the constant can move later.
- **The question for Ev can be theirs**, with the discontinuity at a\* stated beside it.
- **Still unchecked by me:** that the present offset doors accept distance 0 and solve a vertex that a square end reaches.