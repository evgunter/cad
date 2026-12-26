
# Round 2: designer-2, three classes or five

**Not moved. Three, as a lean.** It is close and cheap to reverse, so the orchestrator should pick and log it. I did move on one thing: keep it out of the question put to Ev, as A says.

**A's arguments**
- **"The blend, the chamfer and `EdgeClass` keep them apart."** True, but they do so to build. The blend needs another root for the ball's centre, and the embedding question needs the second order. The outcome for an author is the same: a filleted cusp loses material as a convex edge does, and a slit gains it as a concave one does.
  - One correction: `KnifeEdge` no longer means an unbuilt arm. Its only cause is `NoRoom`, a radius that does not fit. A convex crease has the same kind of refusal, `BallDoesNotFit`.
  - The chamfer is the one real difference, and it refuses by name.
- **"DESIGN groups a cusp as a tangency."** True of contact, which is what that rule is about. The selector sorts by angle of material, and its page must say so. This is a cost in wording, not a contradiction.
- **"Under three, 'the creases' cannot be said."** True, and I have no answer except that nobody needs it. The only use I can find is a chamfer that skips cusps, and that chamfer already names the edge it cannot take.
- **"With five, the atom maps nothing."** A fair point for five. Three needs one small function, which the blend's side choice should call anyway.

**What still stands on my side**
- **Silent against loud.** A calls this real and does not answer it. With five, "the convex edges" drops a cusp and nothing says so. With three, it is included, and a verb that cannot take it refuses. What five can say and three cannot is worth less than that silence costs.
- **Continuity.** A answered a different case (a crease that closes at its ends). Mine is an edit: open a cusp by a small angle and it becomes a convex crease. With five, the same query on nearly the same part gains that edge. With three, the answer does not change.

**Final answer:** `Convex` (below a half turn, cusp included), `Smooth` (a half turn), `Concave` (above, slit included), taken as a set. One `topo` function maps the kept `EdgeClass` to them, and the blend's side choice calls it.

**If the orchestrator takes five:** nothing else in the design changes. The guide and the Python docstring must then say that `Convex` leaves cusps out, and that the edges a fillet acts on are "all but `Smooth`".

**What would change my mind:** a caller that must treat creases and cusps differently and gets a wrong result, not a refusal, when they come together.
