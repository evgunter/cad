## For Ev

**Position after reading: moved.** I now hold the other report's final state: each lane states the width it needs, and N is the least count, three or more, under all of them. My winding lemma survives as the reason behind a quarter-turn entry, not as a separate derivation. I withdraw "6 today, 7 when the clearance moves" as the expected value; I now expect 5 (likely).

**1. What moved me, and what did not.**
- Moved: "the least value the lanes *as written* allow". My derivation required that no boundary triangle could fold by construction. `[mesh.sizing]` says the opposite of its own steps: the step is a first guess from one cell, a check decides, and "where there is none [no proof], nothing is owed and nothing is shrunk in its place". The winding is checked the same way: the fold census reads every triangle, and the chart lane cures a fold by adding a point (up to 32 rounds). Shrinking the cap from 86° to 70° so that a worst-case boundary triangle provably cannot fold is the margin that clause forbids. So my first argument is answered on the value, and stands on the lemma.
- Moved: `reach_graded`'s quarter turn is about the face's window, not a piece. It is also the cone lane's own cure for the same lemma, by grading rows, independent of N.
- Corrected: my figure for the scale probe. A circle's points span at least 2r·cos(cap/2), which is 82% of the diameter at N = 6 and 90% at 8 (I gave 87% and 92%, for equal pieces).
- Not moved: the lemma is true (sure). On a cylinder or cone, a triangle whose third corner is a quarter turn round from a short side along a circle reads as wound into the face.
- Not moved, and missing from the other report: the bored ball's refusal at N = 5 runs under a test-only switch that splits every inside side. A filed row already records that such forced splits fold pieces. It is not a natural refusal. The natural ones begin at N = 4.

**2. One final state or two?** One. The other report is the general form; mine named one entry and claimed it binds. What differs is the rule for admitting an entry. I accept theirs: a width counts when breaking it gives a wrong mesh or a refusal the lane cannot cure, and a refusal that N = 8 also reaches at some other δ or geometry is a defect, not a width.
- Under that rule the winding width has two forms. Over one piece (a lattice cell or a walked chord) it is a half turn, which is the floor of three again.
- Over a boundary triangle's reach it is a quarter turn, and no lane as written *assumes* it: every lane tests it. It binds only where a fold is refused with no cure. The join's split is such a place (a piece that folds refuses its face); whether a wide piece is what folds there is not traced.

**3. Where 6 against 3, 4 or 5 comes from.** I multiplied the cap by the README's boundary reach (1 + clearance) and demanded no fold; they counted only widths a lane assumes. The premise a trace must settle: on the bored ball at N = 4 (δ 3, no forcing), which lane raises `FoldedTriangle`, how far round the folded triangle reaches, and whether that lane has a cure. My expectation: the piece first passes a quarter turn at N = 4 (112.5°; 86.4° at 5), the join refuses on it, and N = 5 is the least count under that width. Only a natural fold at N = 5 with reach between 86° and 92° would restore 6.

**4. The two sentences.**
- "Nobody rewrites a lane only to bring N down": held, as in my first report.
- "N moves by itself when the clearance moves": held only conditionally. N is computed, so it moves when any stated width moves. The clearance is one of those only if a lane states a width over the boundary reach, which I no longer expect. When the clearance goes to half a step, what should be measured is fold rounds beside the boundary, in that unit.

**5. Yours to decide, a line each.**
- (a) Is how round a thing looks, at a δ that asks nothing of it, any concern of the certified mesher? Both reports say no. A yes means amending `[tolerance.chordal]` and keeping 8 as a look.
- (b) Does a width hold N up only when breaking it gives a wrong mesh or a refusal the lane cannot cure? I recommend yes; it follows `[mesh.sizing]`'s rule for steps.

The `MAX_ANGULAR_TURNS` line I would sign (the only clause I would touch; I withdraw my proposed `[mesh.winding]` bullet, since no lane assumes it):

> **structural:** `MAX_ANGULAR_TURNS` is the widest piece of an angular window, in turns: (N + 1)/N², with N = `PIECES_PER_TURN`. N is computed, not chosen: the least count, three or more, whose piece is narrower than every width a lane states it needs. Each such width is a named constant beside its lane, with its reason. Three is the floor: a closed rim has to be a polygon, and a vertex seen at both ends of a period has lattice lines between its copies. N is not a measure of how round a thing looks; the certified mesher has no angular criterion (`[tolerance.chordal]`). No lane is rewritten to bring N down. Among the widths that keep a whole turn at N pieces, this one puts every whole Nth of a turn furthest from a count's edge, 1/(N + 1) of a piece. It is applied once, in `sizing::turn_step` … (the rest as it stands).

**6. Before the number moves, in order.**
1. Re-read `crates/mesh/src` for every live read of a piece's width; the row's table names deleted files.
2. Trace the natural `FoldedTriangle` on the bored ball at N = 4: the lane, the triangle's chart corners, its reach, and whether a cure exists there.
3. Trace the forced-split fold at N = 5 on the same body: is it the same site, and does it occur without forcing?
4. Finish `sweep` at N = 5, and read all 72 cells of the pole-circle row at N = 6 and 5 (it stops at its first red).
5. The slit band at N ≤ 4 and the split of 0 pieces at N = 3: a test's setup, or a lane's width?
6. Rewrite the two volume rows to what is promised; make the count pins compute from N.

## For the orchestrator

- **Met on:** the final state, the admission rule, the volume rows, the pole-circle cell as the fold fix's, the stale table, and `reach_graded`. **Still apart on:** the expected value. They say 3, 4 or 5; I say 5, because natural refusals appear at 4 and I have a named candidate for why (the join's split of a piece past a quarter turn). The gap is one trace wide (item 2).
- **A candidate site for item 2, by reading only.** `join::point_at` keeps the chart midpoint for a torus side whose foot is a quarter turn or more round the tube, and its doc records that chart-midpoint splits folded 46 pieces on a torus. The bored ball's wall at one arc sign is a torus on the lattice. A piece wider than a quarter turn would take that branch. Unsure; it is where I would look first.
- **The other report's `cert::cone_scale` entry** (`|u|·Δu ≤ 32π`) fits the admission rule only loosely: past it the lane refuses, and it bounds a chart's turns times a piece, not a piece alone. It should be listed, but I do not expect it to bind at any N ≥ 3 on bodies under 8 turns.
- **My first report's worked example** (a wall triangle at 92° reading as folded at five pieces) remains true geometry, but in the chart lane that fold is cured by a point, not refused. Do not forward it as a reason for 6.
- **Wording.** I left "No lane is rewritten to bring N down" in the signed line because it is the sentence that stops the next lane from reopening this. If Ev finds it redundant with `[mesh.sizing]`, drop it; nothing else depends on it.
- **Limits.** I read only the one extra file. All claims above remain by reading, none by running.
