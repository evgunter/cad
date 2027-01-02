# Designer B, round 3

**Recommendation: go fully 3-D. A `Path` is one chain in one 3-D chart of its own; the flat stretches' per-stretch coordinates go.** Confidence: **likely** on the definition, **unsure** on one rule inside it (the tip's plane, below).

## The fully 3-D design, in brief

**The chart.** The path's own space. It starts as it does today, by a 2-D point and bearing in the chart's base plane, so `start`, `heading` and the seat on the profile are unchanged. A flat path is written as it is today, with 2-D points: a `Point2` is a place in the base plane.

**The tip** carries a place, the arriving direction, and a plane with a left in it (at the start, the base plane).

**1. The steps.**

| Step | In space |
|---|---|
| `line(len)`, `.tangent()`, `line_to(p)` | one meaning |
| `.toward(ray)` | one meaning, with a third component |
| arc leaving along the tip's direction to a point (`End`), arc through a point (`Via`), `arc_onto(p, dir)` | one meaning: two directions or three points fix the plane. Refusals as in 2-D (collinear) |
| `fillet` at a corner of two lines | one meaning: two lines that meet are coplanar |
| `.turn(δ)`, `.angle(θ)`, arc by radius and side, by bulge, by centre and winding | **none without a plane**: "left", "counterclockwise" and a signed angle need one. They read the tip's plane |
| new: *turn the plane by φ* about the arriving direction | the one added number |
| `fillet` between pieces not in one plane | none; refused by name |

So every written state means something, provided the tip has a plane.

**2. Places and turns are two families of one chain.** Steps by place (`line_to`, `End`, `Via`, fillets at corner points) are the shop's XYZ. Steps by length and turn (`line(len)`, turn the plane, arc by radius and angle) are its LRA. Both exist in PATHS today in 2-D; in space the only addition to the second is the plane's turn. One design holds both (`[recipe.forms]`): a route to a port is written by places, a bender's sheet by turns, each kept as written.

**3. §1b holds whole.** A named point is one place in the part, whichever steps share it. Two arcs about it have one centre; a shared direction is parallel. Nothing is scoped out, and a true coincidence across a bend ("end above the start") can be said.

**4. What joins later, without re-saying anything:** a helix leg (an axis of the chart, a climb, turns), a spline through points of the chart, an arc that leaves a sharp corner out of its plane (`.toward(d)` then an arc to a point), a path through poses or a body's edges (another way to fill the same chart).

**5. One way.** A flat path is today's text. A 3-D point with a zero is a second spelling only as `line(len)` and `line_to(p)` already are: forms, each kept as written.

**6. Document and viewer.** `heading` as today. A 3-D point of the chart is a pose scoped to the path, as `Point2` is to a profile; `[variables.poses]` says a 3-D direction "has no ray form yet", so one is owed. A person draws in the tip's plane, which the viewer shows in space, and turns it: the flat stretch is the editing mode. A refusal names a step and what it lacks: a plane for "left", one plane for a fillet.

## The argument that decides it

**Round 2's own principle, applied once more.** We dropped the one flat drawing because a shared point must be one place in the part. Flat stretches meet that by forbidding a later stretch to name anything earlier. The 3-D chart meets it by making the statement true. The first is a scope rule that exists only to keep false things unwritable; the second needs no rule and lets the true things be written.

## Is the flat-stretch answer a half measure?

Its steps are not: length, plane turn and bend are a permanent part of the full design. **Its coordinates are.** "Each stretch drawn in coordinates of its own" and "no step names another stretch's point" would both be taken back when 3-D points come, since a point after a turn would then be read in the path's one chart. Ratifying them now binds text we would reverse.

## What moved me

- **Ev's question made me write the 3-D design out, and the fact found there:** every PATHS step written by place has one meaning in space, and every step that lacks one lacks exactly a plane, which the flat-stretch design already had to carry. So 3-D is not a second vocabulary, which was my round-0 reason against it (LQ3).

## What is lost

- `line_to((50, 20))` as "50 ahead, 20 left" after a turn. It could return as a relative step.
- Simplicity of the tip. **The unsure part:** what the tip's plane is after a bend written by places that leaves it. Candidates: the plane of that bend; the old plane carried without turning about the path; or no plane, so side-words are unwritable (by tip state, as PATHS does elsewhere) until the author turns or names one. I lean to the last: nothing is guessed.

## For Ev

1. Is a path one chain in one 3-D space of its own, written by places, by turns, or both, with a flat path written as it is today?
2. If the tip's-plane rule is too much to carry now: land only the steps by turn, defined as steps of that 3-D chain, with no per-stretch coordinates. Nothing is then taken back.
