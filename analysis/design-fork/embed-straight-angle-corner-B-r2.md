## For Ev

**My final state moved, and it is now C's.** At a straight-angle corner of one face, the certificate first reads the corner one order up, itself, on the next edge's piece at the vertex. It reads two things. The first is the sign of the edge's bend off the shared edge's curve continued past the vertex. The second is the dip the first order leaves there, at most (rate at the vertex)² ÷ (2 × least bend over the piece), converted to metres and decided within ε. If the bend is toward the face, the corner is read as a convex corner, from its shared edge. If it bends away, or no piece decides the bend, the two edges are read as one curve through the vertex: the run reading, which asks no angle. That run reading is wired on every chart: the table of surface kinds in `reading_in` (`Reflex::Unread` for cylinder, cone and sphere) goes, and the run's own precondition (`reads_curve`) stays as its only gate. Tier 3 keeps nothing new. (likely)

**What moved me: the convex fillet, where the face really crosses the continued line.** It was recorded on the plane-chart row of PR 7320, under "Why not the second-order reading". On an ordinary rounded outline the face lies inside the arc, so the next edge stands on the *wrong* side of the arc continued. A second-order reading can only decide that such a corner is reflex. My first report sent those corners to "typed reflex; refuses on a cylinder, an existing limit". That keeps the surface-kind table, the hole the witness sits in, and refuses valid rounded outlines on curved charts. The run fallback closes it.

**What I keep against A's "run alone" (signs only, no second order).** The two readings prove different facts.
- The run's zero follows the next edge past the vertex. The plane-chart row says it is read "only under a graph separator whose graph runs on along that edge (`graph_run`) … Not under a plane, and not in the carrier arm."
- The line reading proves the face lies on the shared edge's side of its continuation. With that, the partner's own surface can serve as the separator.
- The witness's partner is plane `2v1`. So the run alone may present the corner and still leave the pair with no separator.
- A's argument "two readings of one corner, to keep in step" does not apply. They are not two readings of one fact. Each argues its own region, as `present_corner` already does with its `.or_else` fallbacks.

**Points 1 to 3.**
1. *Final state: changed, to C's.* What decides it: the second-order reading cannot read a corner that bends away from the face, and the run cannot hand the partner's surface a side.
2. *Sibling row: changed. It is not the same question.* What decides it: in the sibling's corners, a second-order advance would make the curve a graph over the axis with unbounded slope at the vertex. No graph separator can use that (graph separators hull the slopes), so it certifies nothing. The two rows share only a symptom: the rate enclosed at the vertex's point contains zero. In the sibling that fact can type the corner stuck sooner, as a sign read at a point with no concession, so its "new ε concession" framing is stale either way.
3. *Words: changed from optional to advised, as C proposes.* What decides it: the new dip is a conceded distance at a new kind of site, one face's own corner. The principle sentence admits it, but the "one order up" sentence lists only contacts along one ray, and its refusal clause is wrong here: an unresolved bend goes to the run, not to a refusal whose recourse is the relative curvature's reciprocal. C's sentences say this and that the body is valid whichever way the edge bends. Text in DESIGN.md that binds later work waits for you.

**Point 4: what the measurement would change.** It runs the run under a switch, and the second-order numbers in `f64`.
- *The run alone certifies `2v1 × 12v1` in both fillet orders, and no must-refuse neighbour certifies.* I would still keep the second-order reading, because of the separator argument above. But I would rank it "defensible, not needed" until a body is shown that the run cannot certify and the line reading can. Absent such a body, A's run-only state is the simpler one, and I would say so.
- *The run presents the corner but the pair does not certify, because no separator signs the run's zero.* That confirms this final state, provided the second-order numbers show the bend toward the face with a dip far inside ε.
- *The bend reads away from the face, or straddles zero at every piece.* The second-order reading does nothing for the witness. The witness then rests on the run (and on whatever separator work it needs). The second-order reading would stay only for corners that bend toward the face, and its value would need a body to show it.

**Confidence.**
- This final state: likely.
- The run needs a graph separator and does not work under a plane: likely, from the closed row's text, not from tracing the code.

## For the orchestrator

**What I checked in the tree** (read-only, on `origin/main`):
- `reading_in`: `Reflex::Unread` covers a cylinder's harmonic or projected curve, a cone's focal or projected curve, a sphere's projected curve, and a torus's straight edge. A torus's wall image gets `OneRun`. A is right that this is a surface-kind table.
- `work/embedchart/a-cylinder-or-cone-reflex-line-corner-is-read-by-no-run.md` (P2 E, open) says the run's argument is written "for any chart and any curve `present_curved` reads". The cone waits on its focal-image row.
- `work/embed/a-line-tangent-to-an-arc-at-their-vertex-is-read-by-no-corner-presentation.md` (closed, PR 7320) holds the convex-fillet argument against the second-order reading. It also holds the "only under a graph separator … not under a plane, not in the carrier arm" limit on the run's zero.
- `work/embedcorner/a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving.md` (PR 8036): 22 of 42 passed after the run. 20 were left untraced.

**What I did not check.**
- Whether any graph separator is built for a plane partner against a run on a cylinder's chart. That is the question my position turns on, and the measurement lane's result answers it.
- A's isotonicity claim (a piece's rate enclosure contains the enclosure at the vertex's point) in `ChartCurve::rate`.
- The face kinds of `12v1` and `X`, and the "crease 5.2e-7 rad" figure. Both A and C doubt that figure; the lane should print it.

**For the unit.**
- Link the new P1 row to the EMBEDCHART P2 row; the build sits in EMBEDCHART's ground (`reading_in`).
- Re-pin `presentation_rows::…ruling_corner` reflex.
- Must-refuse neighbours: a joint slid off tangent so the dip passes ε with the partner under it; the horn (a tie).
