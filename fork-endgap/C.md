# Designer C — first report (For Ev verbatim; For the orchestrator summarised)

## For Ev

**Recommendation (likely): delete the exit certificate. A span end found on the face's boundary is a meeting of the span with that boundary cell, and it owns that meeting's window.** The window is the stretch of the span next to the end that the band cannot separate from the cell. Every reader asks one question first, "is this parameter in an end's window?", and a point that is in it is that end's incidence, recorded once by the end's vertex. Outside the window the face's own placement door decides, against the band, with no `prove`.

**Terms.**
- *Cell*: a vertex or an edge of the face's boundary.
- *Window of an end*: the run of the span, starting at the end, whose points are not decided more than `escalate` from the cell the end was placed on (OnVertex or OnEdge). Its far edge is read the way `curve_pair` reads a meeting's window: a piece that is not cleared is kept, and a kept piece only widens the window.
- *The door*: `contain`'s placement. It reads distance to each vertex, then to each edge: on below ε, refused in the gap, off past escalate, and only then In/Out.

**Premise check.**
1. The question is the right one, but "cannot separate from the end" is measured against the wrong thing. Today it is the chord to the end *point* (`Span::end_chords`, and `bool_touch_end_chord` in the PR). The thing that cannot be separated is the end's *meeting with the cell*. The band locates where two curves cross only to within about ε/sin α along each one (α is the angle between them). So a point of the span at chord 5ε from the end, 4ε outside the rim, is still a candidate place for that same crossing. The band cannot say whether the seam leaves the face at the end or there, so the point belongs to the crossing.
2. The real gap is one level down. The geom-brep README and `curve_face`'s module docs already state the ladder: the span's ends, then the span against each boundary edge through the curve-pair table, then the interior, which "reads only what the rungs before it left undecided". The composite lane (`reduce::composite_count`) and `face_reading` skip the boundary rung and go straight to `cross`. So the interior reading meets the end's boundary meeting with no rung to hand it to. The exit certificate is a second, private boundary reader that re-derives the edge's side from tangent lines and decides it in ℝ. `curve_face::boundary` also throws away the `Hit::End` meetings it finds, which are exactly the ones this case needs.

**The final state.**
- `curve_face::read`/`boundary` returns each meeting of the span with a boundary cell **at a span end**, together with that meeting's window. Today it drops them.
- `Span::place_param`/`ends_place`: a parameter in an end's window is `Place::End`. Where no boundary meeting is in play, the window is the end's own chord ball, meaning a chord not decided past escalate. That replaces "a chord in the gap is an error". It is what `wall_crossing`'s doc already says ("a root the band cannot separate from an endpoint is that endpoint's own incidence"), now with a definition behind "cannot separate".
- `composite_count` and `wall_crossing`: a root in the window is `OnSpan::End`, never `Inside`, so it is never split at and never placed by the door. The endpoint rows mint the vertex's record on that cell, as they do now.
- `carrier_touch::off_face` and its twin `face_reading::localize`: a piece wholly inside a window is the end's, which widens today's end-chord settle. A piece past every window is read by the door's own margins on the same points the crossing lane places: the curve point, as `place_crossing` places `carrier.eval(t)`. `Exit`, `tangent_line`, `by_exit` and the `bool_touch_exit_*` rows are deleted.
- The door is unchanged. It is never asked about a window point of the span.

**Why one point gets one answer.** Inside the window the door could only say On(cell) or refuse; it never reaches In or Out there. The window says "the end's incidence on that cell", so it answers where the door cannot and never contradicts a decided door answer. Outside the window the point is decided more than escalate from the cell. That is the door's own margin, so the door decides it, and all readers read the same margin.

**Worked examples.**
- *The witnesses.* The seam leaves the rim crosswise, about 90° in the tangent plane (the PR measured `f = 2.25·t⁴` against the cylinder). Its window is about escalate long. Past it, the points lie more than escalate above the rim, and the door reads them Out. The quartic in-band run up the wall beyond that is off the face, nothing in the trim region refuses, and both witnesses pass this stop.
- *The review's crossing.* It sits 0.1·R along the rim from the end and 0.5ε outside it. The probe curve lifts 0.3·R off the rim between the end and the crossing, so the crossing lies in a separate meeting with the rim and not in the end's window. `cross` counts it, the door reads it `OnEdge`, and it is kept.
- *An end at a split vertex V of the rim* (the PR's split-rim case). The window must be measured against V *and* the edges at V, which is why it is the boundary rung's meetings and not one chord. Just past V's chord ball, a crosswise seam is still within escalate of the rim arcs. With a window measured only by chord to V, those points fall in the arcs' gap and refuse again.
- *Entering the face tangentially.* The window takes the few-escalate stretch beside the rim. Past it the run lies In the face within the band of the carrier, which is an undecided window, and it refuses. That keeps the PR's "one entering is not" row.
- *A grazing or running exit* (α near 0). Either the curve-pair rung reads a shared run, which is a coincidence and goes to the coincidence door, or its window is long, or it cannot decide and refuses. None of these is guessed.

**Alternatives.**
- **(B) Keep the exit, but decide its side by the band** (cleared only past escalate). This is sound, and both witnesses refuse again: points at chord ε–10ε are in the gap of both the end and the edge, and nothing owns them. It is the honest fallback if the boundary rung cannot be given windows. It is easy to reverse.
- **(C) The PR as it stands, deciding the side with `prove`.** This drops a meeting the door keeps, as the review showed. It also contradicts the README's "a window … with no boundary of the face reaching it … any other window refuses the face reading", because the exit clears exactly a window the boundary reaches. Reject.
- **(D) Widen only the chord rule** (`end_chords`: gap counts as End, no boundary windows). It is smaller, but it fails in two places. One is the strip escalate < chord < escalate/sin α. The other is the split-vertex case above, where points just past the chord ball are in the edges' gap. Worse than A.

**Ratified text I would change.** I cannot tell whether Ev wrote these sentences. They land at graft commit `a83555573` in this shallow history, so their provenance is unchecked.
- geom-brep README, curve × face: "any other window refuses the face reading" becomes "any other window, **less the windows of the boundary meetings at the span's ends**, refuses …". Add one sentence: "a meeting within the window of a boundary meeting at an end of the span is that end's".
- Code docs, which Ev has not ratified, follow: `Span`'s module docs ("The place"), `wall_crossing`'s sentence, and `junction_end_window`'s "Below σ*" paragraph. That reader treats roots with side in (ε, escalate) as off, by an ℝ concavity bound. In window terms they are the end's, which is the same answer with a stated reason.

**Confidence.**
- *Likely* on the recommendation.
- *Sure* that the PR's `prove` side reads points the door reads `OnEdge` (the review's probe A shows it) and that it conflicts with the README sentence above.
- *Likely* that the window and the door tile on one margin. The window's far edge widens by at most one floor piece. DESIGN treats K as a policy dial, sound for any K > 2, and that holds only because every reader takes the window from one place.
- *Unsure* whether `off_face`'s ball needs its extra `+escalate` about the foot. If it does, a strip about one escalate wide past the window stays unclearable, and the piece reading has to read the curve points as the door does.

## For the orchestrator (summary)

- Built nothing, ran no probes. Unchecked and feasibility-deciding: whether `curve_pair::meet` for spline × circle/line gives a usable window for a meeting at the span's end (`Hit::End`); whether the witnesses' end is decided OnVertex at a split vertex; how far klein's neck end (`f ~ t²`) reaches toward its rim.
- Brief correction: the door does not read in-gap points `OnEdge`; its pre-pass refuses in the gap. The review's crossing is 0.5ε off, below ε.
- Defects off the question: `curve_face::boundary` drops `Hit::End` meetings; `composite_count` and `face_reading` skip the README's boundary rung while `carrier_cross` runs it for spline faces; `junction_end_window` decides roots in the rim's gap as off by an ℝ concavity bound (same class as the PR's `prove`).
- If the window work is deferred, the band-decided exit is the safe interim, witnesses re-pinned to the refusal.
