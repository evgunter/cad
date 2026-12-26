# Fork: what an opening of a shell means, PR 10226 revisited

- Protocol: docs/DESIGN-FORK-PROTOCOL.md at e4f7f90fbd (first written as a4f33525016, the graft of a shallow clone).
- Bytes: 80 (arm), 97 (labels), 2026-12-26T07:14:13Z. Arm: three designers. Labels: mod 3 = 1 is Fable's label (0 A, 1 B, 2 C).
- All are dispatched concurrently as agents on the orchestrator's machine, with one statement (PROBLEM.md here).

## Round 1, as delivered 2026-12-26 (tokens as the harness reports them)
- A: 07:15-07:22Z. B: 117,292 tokens, 307 s. C: 145,570 tokens, 300 s.
- A: opened faces do not move, rims flat; where a kept face runs smoothly into an opened one, a step t high along the shared normal. Sure that square everywhere is wrong, likely on the step. Framing rejected: in part. Changes ratified text: y.
- B: opened faces do not move, rims flat; a smooth neighbour refuses, with the recourses to open it too or to cut. Likely. Framing rejected: y ("where do the walls end" assumes ends). Changes ratified text: y.
- C: a wall is the part of the body within t along its normals: flat where the mouth widens, square where it narrows or is smooth. Likely. Framing rejected: in part. Changes ratified text: y.
- Agreement: all three leave square ends everywhere; three different final states.
- A, first report: 167,039 tokens, 400 s.

## Round 2 (each shown the other two first reports and R2.md; 07:22-07:27Z)
- A holds. B moves to A (its recourse fails on the box opened at its side, whose outline moves with t; the body already holds which edges are smooth). C moves to A (its own answer silently gives a rim nobody asked for on narrowing mouths, and a refusal is loud).
- Agreed: opened faces do not move, flat rims at creases, a strip t high along the shared normal at a smooth edge. What would move them: a count showing that ordinary parts meet the opened face at shallow creases more often than their mouths narrow. Fallback if Ev dislikes the strip: A says refuse at a smooth edge, B says C's first answer, C says refuse.
- B and C both corrected A's wording ("the two do not meet again" is false beside a concave round, or a flat wall under an opened round): the reason is local to the edge.
- Tokens after round 2 (cumulative, as reported): A 186,949; C 165,627; B in its notification.

## Round 3 (after Ev's comment of 2026-12-26 18:18Z, with R3.md; none shown another's round 3; 18:20-18:27Z)
- All three find that the halfway rule is exact for sets of faces and needs no corner rule, that it slopes a plain box's rim at 45 degrees, and that Ev's comment rules out the agreed answer of round 2.
- All three move to C's first answer, square cut off at the opened face: A likely, C likely, B leaning ("unsure"; halfway if Ev accepts the box).
- Tokens (cumulative): A 215,774; B 174,163; C 190,216.

## Round 4 (after Ev's comment of 2026-12-26 18:36Z on separate modes, with R4.md; none shown another's round 4; 18:37-18:44Z)
- All three: modes, three of them (flat, square cut off, mitred), one per shell, stored, required by the kernel, none borrowing another's end; plain square left out. A: sure of modes, likely on mitred. B: likely, unsure of mitred now. C: likely.
- Tokens (cumulative): A 231,313; B 188,614; C 205,762.
