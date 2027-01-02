# Designer A, round 4

**The design.** A path is one PATHS chain in a 3-D space of its own. Points and directions are places and directions of that space. Every flat word keeps today's meaning, read **as seen from the path's +z**. A bend that leaves the flat names the direction it bends toward.

```text
by turns:   start(0,0).angle(0).line(100) .tangent().arc_to(Sweep{30, Left, 90°}) .tangent().line(80)
            .tangent().arc_to(Sweep{30, toward +z, 90°}) .tangent().line(60)
by places:  start(0,0).fillet(at A, 30, toward B) .tangent().fillet(at B, 30, toward C) .tangent().line_to(C)
            A = (130,0)   B = (130,140)   C = (130,140,90)
```

Confidence: likely.

## 1. Which way a bend turns: one primitive, a direction

A bend's side is the half-plane from the tangent that holds a given `Direction`.

| Test | Toward a direction (A) | The tip's plane (B) | Angle from a carried left (C) |
|---|---|---|---|
| Bender's sheet | an earlier bend's side, turned by φ: as written | as written | each rotation added to all before it |
| "Bend up" | says so | φ must be worked out | `Up` is up only while the path is level |
| After a bend by places | says so | the author must name a plane first | a left that no written number shows |
| Setting off along z | says so | the base plane does not hold the path | refuses |
| First bend edited | +z stays up. A spun side goes with its bend | moves with the path | moves with the path |
| To hold in mind | nothing | the current plane | the whole path so far |

The bender's rotation needs no second primitive: DESIGN already lets a 3-D direction be "read off a role or spun from one" (`[variables.poses]`). So it is an earlier bend's side, spun about the path.

`Left` and `Right` are directions too: +z crossed with the tangent, and its reverse. They depend on the tangent alone, so nothing is carried. Where the path runs along z the step refuses and offers `toward`.

## 2. A flat path

Today's text, unchanged. I give up zeros and my fixed start, for C's reason: a point is the path's origin moved by slides, and a flat point has no third slide. Existing documents and `heading` keep their meaning. A path that sets off along z has no left for `heading` to place, and refuses at the sweep.

## 3. Today's steps, in a path

| Step | In space |
|---|---|
| `line`, `line_to`, `.tangent()`, `.cusp()`, `.toward`, `End`, `Via`, `arc_onto` | as now |
| `.angle(θ)` | as now: a level direction, θ from +x about +z |
| `.turn(δ)` | δ toward the left, or toward a named direction |
| `Sweep`, `ArcLen`, `Radius` | the side is `Left`, `Right` or a direction |
| `Bulge` | its sign is left or right of the chord |
| `Center` | winding as seen from +z. Refuses an upright plane, or a half circle that is not level |
| `ellipse_to` | as `Center` |
| `fillet` onto a written line | kept. Refuses by name where the two sides do not meet in one plane |
| new: `fillet(at c, r, toward q)` | the corner is written, since lines in space seldom meet |

Nothing leaves. In round 3 I saw no meaning for `.angle` and winding. "Seen from +z" is one.

## 4. One table

Each row of `transition_table!` states its own type and bounds, today over `Point2<T>`. Since every flat step now has a meaning in space, the flat table is the space table with fewer side and fillet forms. So one table can serve both, over a space that supplies its point, direction and side types. The typestate and the junction rule (the sine between two tangents, levered by the shorter arm) are shared. What is written twice is some closed forms and the lowered leg, which gains a plane. I read this and did not try it.

Two tables would not send me back after all: what must not exist twice is the *meaning* of a step.

## 5. Too complex?

| To learn beyond a flat path | |
|---|---|
| Fully 3-D | a point may have a z; a bend may say `toward` |
| Flat stretches | a step that turns the plane, and its sign; axes that start afresh; nothing before the turn can be named |

**Two against three**. Rounding at a corner is one more, for those who write by places.

## 6. Left to the build

The words; a half circle by its centre; setting off along z; fillets against arcs out of plane; when the spun side arrives, since reads of earlier pieces are not built.

**The ratified principle:** *a path is one chain in a space of its own; what it writes is a place, a direction or a length there; a bend not fixed by points names the direction it bends toward.*

## For Ev

1. That sentence, with both spellings of the tube, and flat stretches beside it.
2. `Outline`, unchanged.
