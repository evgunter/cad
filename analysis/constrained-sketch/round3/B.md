# Designer B, round 3

## What the numbers did
- **Closed forms order nearly every real sketch, but only with a large planner**: one piece at a time 59.6 / 29.7%, with clusters and carried values 99.4 / 95.4%. My threshold also asked that a stated side settle every two-root step, and it does not (57 / 83% are a side of a line). Written sides stay withdrawn.
- **The path holds for edits**: 0 walls in 6,400. I set 5%.
- **The path from a rough drawing arrives, with proof, at another figure** in 62 and 519 of 1,700. This changes something.

## A short test of the caution (`B/r3/steps.py`)
The slot and a rounded rectangle with the unknowns as numbers in steps (a tangent arc is the step's construction), the misfit followed to zero by plain Newton, no proof, 100 starts each.
- Slot: **0 other figures** at 5, 10 and 20% noise, where the spike's gave 0, 11 and 120 of 200. But 7 to 42 of 100 did not arrive.
- Rounded rectangle as eight chained steps: almost none arrived at 5% (singular values spread over 2e4, since each bearing-taking step compounds those before it). With the radius read unsigned, 45 of 100 arrived at another figure; signed, none.
One crude fixed-step follower, two sketches; an adaptive rerun was too slow and I stopped it. My reading: a constructed tangency removes the spike's wrong figures, an unsigned measure brings them back, and step numbers are poor unknowns to *solve in*, though right to *store*.

## The questions
**1. The rule that picks.** *Later edit:* unchanged, the straight path from the drawing (sure of the number, likely of the rule). *First solve:* the rule stands, but the numbers add two things to it (moved by the spike's section 6).
- **The drawing declares handedness, and the path keeps it.** Each wrong arrival the spike describes is a discrete fact changing on the way: a centre crossing its chord, a joint becoming a cusp, an edge passing through no length. So the path runs with those facts fixed (the replay's recorded decisions, and the sign of every signed measure a relation reads), and a change on the way refuses and names it. That is what tells the person. It is my Q4 widened: a guard that selects nothing, not a second rule.
- **Every measure a relation reads is signed or directed.** The unsigned form is where the other roots live.
- In the editor a relation arrives alone with a redraw after it, so each path is short. In Python evaluation should list the discrete facts it took from the guesses, for the author to assert. Neither was measured.

**2. What reads the relations.** One reading is defined, the path's solution; how it is computed is the implementer's means (likely). Ev is asked only that our own solve runs inside evaluation and `[open.sketch-solver]` closes without ezpz. For the first build I differ from A's round 2: **the coupled solve first, on the lowered graph of pieces, after exact elimination of what is linear** (which leaves no unknown in four of the spike's seven sketches). It builds every sketch. A's order (planner first, the rest `Unbuilt`) refuses 5 to 20% of fully fixed real sketches with clusters, and 40 to 70% with the simple rule. The planner follows, for what it makes provable: findings, never a body (`[intent.structural]`). Moved by the corpus's first table.

**3. The drawing after a redraw.** It is a solved assignment; A's round 2 still says no solved number is stored (sure). The rough-drawing numbers make the redraw necessary: without it every evaluation repeats the risky first solve. For Ev: *"The drawing is the figure the person last accepted: each sketched number, and each value the profile read, as they stood at that act. Only an act of the person writes it (drawing, dragging, adding or removing a relation, redrawing), never a rebuild. After such an act its numbers solve the relations. It is the one datum that picks among solutions, and it is typed and keyed by variable."*

**4. A stated relation and the lint.** Yes, from the first build (likely): parallel, on, tangent or equal is a statement of the first rung of `[coincidence.structural]`, as a mate is. A's point that a square root survives the second rung adds to this and does not replace it.

**5. Structure along the path.** Yes, as in 1 (likely). A repeat's count is written, so today's count is used and the drawing is a rough start under it; a sketched number of a copy the drawing never held refuses as unfixed. A replay decision is found, not written, so it is the drawing's, and a flip refuses.

**6. Hold or pin.** Hold. A's argument moved me: a pinned 23.41 mm cannot be told from a typed dimension, so the editor cannot release it when the next relation arrives. The corpus makes this the commonest act (58% of Onshape sketches are not fully fixed), and over-fixing the commonest refusal (53% carry a redundant relation).

## Recommendation, to be read cold
A sketch is a profile written in steps, as today. A number in a step may be *sketched*: drawn, not meant. *Relations* (distance, angle, parallel, tangent, equal) between the profile's pieces fix the sketched numbers, and a dimension in a relation is an ordinary variable. A sketched number that no relation fixes must be *held where drawn*, visibly, or the sketch does not build. A relation too many refuses, naming the whole set.

Where relations admit several figures, the one built is reached from *the drawing* (the figure the person last accepted) by moving every value in a straight line to its present one. A proof shows that this figure is the only one along the way. If two figures merge on the way, or the figure would change handedness (an arc to the other side of its chord, a corner to a cusp), evaluation refuses and says where. A rebuild never rewrites the drawing; an act of the person does, and it then holds a solution.

Our own small solver computes this inside evaluation: exactly where the equations allow, by Newton with an interval proof elsewhere. A stated relation counts as establishing its coincidence, as a mate does. W1 to W8 are replaced for sketches, and `[open.sketch-solver]` closes without ezpz.

**Strongest argument against:** what picks the figure is a set of coordinates. A person reads it only as a picture, a Python author supplies it as guesses, and two documents that state the same things can build different shapes. A guess of the wrong handedness builds the wrong part, with a proof attached.

## Do I agree with A?
On the stored form, the one rule, holds, and both refusals: yes. Not on three things: A's sentence that no solved number is stored (3); which reader is built first (2, though it is means); and the handedness guard with signed measures (1 and 5), which A's round 2 lacks.

## Limits
My test's "did not arrive" counts overstate walls. The guard's refusal rate on honest rough drawings is unmeasured, and could sink it.
