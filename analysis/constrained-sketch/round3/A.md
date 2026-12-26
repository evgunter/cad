# Designer A, round 3

## A test in step form

I reran rough drawings with the unknowns as numbers in steps, tangent joints built in, and directed headings (`A/stepform.py`, `A/sweepform.py`; followed in small steps without proof, 60 draws a row, noise of 5, 10 and 20%).

| Tangent arcs written as | Draws | Arrived elsewhere | Wall |
|---|---|---|---|
| "to this point" (`End`), turn read off the drawing | 720 | 197 | 173 |
| "this radius, left, about this angle" (`Sweep`), turn written; the last arc of a loop still `End` | 540 | 23 | 30 |

**In every one of these 423 failures the drawing itself had an arc bending the wrong way or a line running backwards. Every drawing that turned as meant arrived at the meant figure.** All 23 in the second row are the closing arc. So the spike's cusps do not carry over, but the problem does, and it is about one thing: which way each arc turns. This noise is harsher than a person's: a wrong early number swings everything after it.

## The questions

**1. The rule that picks the solution.** *(edits: likely; first solve: likely, small test)*
- **Later edits: unchanged.** 0 of 6,400 ordinary edits refuse. The 270 of 600 that change a sign mostly pass through a shape that does not exist, or whose meaning is arguable. A refusal is right there.
- **First solve: same rule, but the turn is written wherever a step has a place for it.** That is no second rule. `side` is already a literal of `Sweep`, and structure is literal (V2). So the tangent-arc tool writes `Sweep`, with radius and angle sketched.
- **What tells the person:** in the editor, the drawing is a replay, so a wrong turn is on screen before any relation is added. In Python, evaluation lists each choice that only the drawing made ("arc 4 turns right, as drawn"). A proof says the figure is the one *drawn*, never the one *meant*, and the text must say so.
- Written sides as the rule: my own bar was 95% of two-root steps, and a side of a line is 57% / 83%. It fails.

**2. What reads the relations.** *(likely)* **First build: exact elimination of what is linear, and one coupled block for the rest.** Which closed forms join later is the implementer's means. Ev is asked only whether a numerical solve may sit in evaluation.
- I change my round 2 here. I said ≥98% would drop the coupled block, and Onshape reaches 99.4 (FreeCAD 95.4). But that takes rigid clusters *and* carried values, a large planner that still leaves a remainder. One piece at a time plus linear elimination leaves nothing nonlinear in 81% / 70% of sketches. The block covers the rest with one mechanism.
- My reason for closed forms was provable coincidence. Question 4 supplies that more simply.

**3. The drawing after a redraw.** *(sure)* B is right: it is a solved assignment, and "no solved number is stored" was wrong. For Ev:

> The drawing says which solution is meant, and never what a number is. After a redraw it holds solved numbers, with the values they were solved under. This is the one place where a document stores what it could compute, because nothing else says which solution its author accepted.

It follows that two documents alike in all but their drawings can build different shapes.

**4. Relations and coincidence.** *(likely)* Yes, from the first build. B moved me. A relation is one of "the document's statements", and it holds wherever the profile builds. The rule: a relation that makes two poses one (parallel, on, concentric, at offset `d`) establishes that, as a mate does. One that only equates two lengths makes no poses one. Identities *derived* through solved numbers stay findings.

**5. Structure along the path.** *(likely)* Yes, narrowed. Each discrete choice that a measure rests on (a turn, a fillet's candidate) is taken at the drawing and held. If it stops existing on the way, evaluation refuses and names the step. What no measure rests on (joints, whether trims fit, crossings) is judged at the end only, because a rough drawing often fails those.
A repeat's count is today's along the whole path, so changing it does not refuse by itself. *(unsure)*

**6. Hold or pin.** *(likely)* Hold, which B's round 2 also says. 58% of Onshape's sketches and 17% of FreeCAD's are not fully fixed. Pinning would fill those documents with dimensions nobody meant.

**7. One the numbers add: redundant relations.** *(likely)* 53% / 39% of sketches contain some, with a median of two. Refusing each would be constant friction. The rule stands in evaluation, but the editor stores a relation that the rest already imply, and that holds, as an assertion, and says so. So assertions over 2-D measures belong in the first build.

## Recommendation, for Ev cold

**A sketch stays a profile written in steps. A number in a step may be *sketched*, meaning drawn roughly, and *relations* (parallel, equal, 20 mm apart) fix it.** Today a clicked 23.41 mm and a typed 20 mm are stored alike, so the document records numbers nobody meant.

- **Stored:** the steps, the relations, and the *drawing*: the sketched numbers and the values they were drawn under. Names do not change when a sketch is re-solved.
- **Which solution:** move all values in a straight line from the drawing's to today's, and keep the solution that follows, proved unique all the way. Where solutions merge or a choice stops existing, refuse and say where. A changed dimension never rewrites the drawing. An arc's turn is written in its step where the step has a place for it. Any other choice made by the drawing alone is listed.
- **Solving:** our own, inside evaluation, after exact elimination. No outside solver.
- **Coincidence:** a relation that makes two poses one establishes it, as a mate does.
- **Too few relations:** evaluation refuses. The editor writes what is left as "held where drawn", visibly.
- **Too many:** evaluation refuses, naming the whole set. The editor stores an implied relation as a check.

This replaces W1's form, W2, W3 and W6, keeps W4, and closes `[open.sketch-solver]`.

**The strongest argument against:** a picture decides which shape is built. Two documents with the same steps, relations and dimensions can differ, and a rough guess typed in Python can give a wrong figure with no refusal. Written sides would avoid that, but they do not cover every choice, and adding a relation changes which ones are needed.

## Do we agree?

**Yes, on the whole final state.** I accept B's Q2, Q3 and Q4. Three things are mine and B has not answered them: turns written in the step and the rest listed (1), gates judged only at the end (5), and implied relations stored as checks (7).
