# Round 3: the numbers, and what is still open

Read: the other designer's round 2 (`A-round2.md` or `B-round2.md` here) and both evidence reports (`solver-spike.md`, `sketch-corpus.md`). Both reports are evidence and recommend nothing. Their code is on `sketching/solver-spike` and `sketching/sketch-corpus`.

## The thresholds you set, and what was measured
| You asked | Set by | Measured |
|---|---|---|
| Share of fully fixed real sketches that closed forms order | A with unknown values carried: ≥98 / 85–98 / <85. B: ≥98 (with sides deciding every two-root step) / ≤90 | Onshape / FreeCAD: one piece at a time 59.6 / 29.7; the same with values carried 84.6 / 59.4; with rigid clusters 95.1 / 79.9; clusters and carrying 99.4 / 95.4 |
| Ordinary edits where the path refuses though a person sees one answer | A >2%. B >5% for edits up to half | 0 of 6,400 up to ±50%, 3 of 3,200 at ×/÷3, where no dimension changes sign. 270 of 600 where one may, on two sketches made to provoke it |
| First solves from a rough drawing that refuse | B >10% | Refusing is rare. **Arriving, with proof, at a figure other than the meant one is not**: arcs drawn as by a tool, 62 of 1,700 at 5% noise and 519 of 1,700 at 10% |
| Two-root steps settled by a side a person already stated | A ≥95%. B "every" | A side of a line is 57% / 83% of the steps, and 55% / 71% of those come from a size. Low counts (mirror choices of clusters are left out) |
| Pieces of path for an ordinary edit | A median >10, or 0.1 s for a rebuild | 1 piece at 1%, 4–15 at ×1.5, 10–41 at ×3; 0.04 to 240 ms, on the full system in unoptimized code |
| Sketches using a relation that equates two unknowns | A <5% | 57% / 66% |

## What to be careful of
- The spike's unknowns are point coordinates, and a tangency there is a relation. In the design that you both hold, the unknowns are numbers in steps, and a step that leaves tangent already says so. Whether the rough-drawing result carries over to that form was not measured. Say what you think, and test it if a short script can.
- All starts and edits in the spike are synthetic noise. In an editor, relations may arrive one at a time with a redraw after each; in Python they arrive at once with hand-written guesses.
- "Ordered" in the corpus is a statement about the graph of points and lines, and not about steps.

## The questions
1. **The rule that picks the solution.** Do the rough-drawing numbers change it, for a first solve and for a later edit separately? If a wrong figure can be arrived at with proof, what tells the person?
2. **What reads the relations, and what is in the first build:** closed forms (which ones), a coupled block, or both, and is that a design decision for Ev or the implementer's means?
3. **B's Q2:** after a redraw the drawing is a solved assignment. Is that so, and what sentence does Ev ratify?
4. **B's Q3:** does a stated relation establish its coincidence for `[coincidence.structural]`, as a mate does, from the first build?
5. **B's Q4:** does the path run under the replay structure recorded at the drawing and refuse by name when it flips? The same for a repeat whose count changes.
6. **Hold or pin** (A's D4): is a leftover number written as "held where drawn", or as a dimension?

For each: your answer, your confidence, and whether the other's report or a number moved you. Then your recommendation in full as it now stands, in a form that Ev could read cold, in under 300 words, with the one strongest argument against it. Say plainly whether you now agree with the other designer, and if not, on exactly what.

Under 1,200 words. Write it to `round3.md` in your own folder, and hand back a summary.
