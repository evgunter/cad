# Round 3, designer C: I move. A compact fitted curve, and no new kind. `likely`

**The stored curve is a compact fit. `Spiric` stays only until the fit is fast on its pose.** Two named facts moved me.

## What decided it
- **My own check removed my reason** (a formula evaluates over a box, a fit cannot). No curved pose builds over a box wider
  than ε in a radius today, circles and `Spiric` included. Below ε a fit can have a lane as a proposal (`[scalars]`).
- **B found the reader that round 2 named as a condition**: a `Spiric`'s image on a face has one form per home surface.
- **The figures are enough**: everyday unions at 0.25 to 0.71 s. The tilted torus at 1.25 s keeps `Spiric` for now.

## The rule
**A curve earns a kind when some reader that exists takes from it a thing that no curve fitted within ε can give at any
cost. Time is not such a thing while the fit meets the mark.** What qualifies: a quantity that a user, a file or a later
operation names (a radius, a centre for a mate, a STEP entity); the curve for every member of a box wider than ε.

| curve | by the rule |
|---|---|
| line, circle, ellipse | earned: dimensioned, mated, a file entity each (the ellipse narrowly, by its named axes) |
| hyperbola, parabola | not earned: an exact rational spline gives all of it (as PR 5652 has it) |
| `Spiric` | not earned: nobody names it, no file entity, no box wider than ε today. Kept as the current means of the mark |
| the square-root class | not earned today. Earned on the day curved poses build over a practical box, and not before |

**Ev's rulings.** PR 5652 fits: no kind where a spline gives everything. PR 1858 chose `Spiric` when no fitted route built
a torus; one now does. But Ev's words there ("surely ... we'd want to do something like that") lean to formulas: ask.

## Text I would change in `crates/geom-brep/README.md`
- C1's headline becomes: "**C1 — The curve where two surfaces meet is stored in a kind of its own only where a reader
  takes from that kind what no curve fitted within ε can give; otherwise it is stored as a fitted curve.**"
- Rung 2 gains: "The `Spiric` is kept as the current means of meeting the time mark on its pose, and not by this rule."
- "The kinds of curve are closed" gains: "A section with a formula but no exact NURBS form (one square root over an
  angle: a rod through a ball off its axis) is a fitted curve whose spans are placed by measured miss."

## The strongest argument left against me
A fit over a box wider than ε has no meaning, now or later: its spans are chosen at one member. If error propagation is
to reach parts with off-centre holes (`[pure-model]`), the kind returns with its reader arms: deferred, not avoided.

## The question for Ev
**Should a curve get a kind of its own only where something reads from it what a spline within ε cannot give (a radius
someone dimensions, a file entity), and not for speed while the fit is fast enough?** *Yes* (recommended): a rod through a
ball is a compact spline, about 0.3 s, and `Spiric` retires once a tilted torus is as fast. *No*: one formula kind replaces it.
