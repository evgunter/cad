# Designer B, round 4

**The design I end on: A's primitive, with the flat path kept as today's text.** A bend that points do not fix says which way it turns by a *side*, and a side is a direction of the path's space. `Left` and `Right` stay, as one form of a side. Confidence: **likely**; **unsure** where marked †.

## The tube

```text
by turns:   start((0,0)).angle(0).line(100)
            .tangent().arc_to(Sweep{30, Left, 90°}).tangent().line(80)
            .tangent().arc_to(Sweep{30, toward(0,0,1), 90°}).tangent().line(60)
  the second side as a bender writes it:  from(bend 1, turned 90°)
by places:  start((0,0)) .corner((130,0), round 30) .corner((130,140), round 30) .line_to((130,140,90))
```

## 1. Which way a bend turns

**One primitive: the side is a direction** (the half-plane from the tangent that holds it). Three forms, each lowering to it:

- **a written direction**: "bend up" is `toward(0,0,1)`;
- **`Left` / `Right`: left as seen in plan**, i.e. the base plane's normal crossed with the tangent. In a flat path this is exactly today's meaning;
- **an earlier bend's side, turned by φ about the path**: the bender's rotation. It is a read of an earlier piece, which §1b already has as a mechanism.

| Test | A (direction, or earlier bend) | B round 3 (tip's plane) | C (carried left) |
|---|---|---|---|
| bender's sheet | the third form | yes | no: the sheet's rotation is from the last bend; C's angle is the running sum, a derived number |
| "then bend up" | written | only by working out φ | only while left is still level |
| after a bend by places | no state needed | no plane: author must name one | defined, but nobody can see it |
| sets off along z | fine | — | refuses, as C says |
| earlier bend edited | "up" stays up; "90° from bend 1" stays that | relative only | changes with every earlier bend |
| reader holds | nothing, or one named bend | the current plane | the whole path |

**I give up the tip's plane.** A's fact: a written side needs no state, so the rule I was unsure of (what the plane is after a bend by places) has nothing to decide. My plane turn survives as the third form. **C's carried left loses** on the sheet and on what a reader must hold. It is the section's left, and could join later as a fourth form.

## 2. A flat path

**Today's text, unchanged, and that is the one way to write it.** A 2-D point is a place in the base plane; `Left` means what it means now; `heading` is untouched, so existing documents keep their meaning. A's zeros are a second, worse spelling of the same place and make `Left` a direction to compute at each bend. C's slides are a means of holding a point, not an authored form. Three numbers are a form of a point (`[recipe.forms]`), for a place off the base plane.

## 3. Step by step

| Step | In a path |
|---|---|
| `line`, `.tangent()`, `.cusp()`, `line_to`, `.toward`, `End`, `Via`, `arc_onto` | as now, points of two or three numbers |
| `.angle(θ)` | kept: the direction at θ in the base plane, a true direction of the space |
| `.turn(δ)`, `Sweep`, `ArcLen`, radius arcs, `Bulge` | kept: the side is `Left`/`Right` by default reading, or written. Plan-left refuses by name where the path runs along the base normal† |
| `Center` | points fix the plane; winding is read in plan, and an arc in a plane square to the base plane is written by `Via` or by side† |
| `fillet` onto a written line | kept; refuses by name if the lines do not meet, as a target off its ray does. The corner-point form above joins it |

A and C drop `.angle`, `Bulge` or winding from a path. I keep all: each has one meaning once `Left` is plan-left, and a flat path stays in the profile's language.

## 4. One table

`transition_table!` (`crates/profile/src/path/program.rs`, PATHS §2c) declares a row as state, verb, kernel function, next state. With no tip plane, **the states and the rows are the same in two and three dimensions**: plain point, directed, leg end. Junction rules read the angle between two directions. Declared twice: each verb's arithmetic where it reads a side, and the point's type. So one table, generic in the space†. Read by its shape, not verb by verb.

## 5. What a tube's author learns beyond a flat path

- **Here, two things, both optional forms:** a point may have a third number; a side may be a direction or "from bend k, turned φ".
- **Flat stretches, three, all compulsory:** the plane-turn step; where the new origin and axes are; that nothing before the turn can be named after it.

## 6. Left for the build

The names of the side's forms; `Center`'s reading off the base plane; the corner form's spelling; how the table is made generic; how a 3-D point is held. **Not open:** one space; a written point is a place; a side is a direction; a flat path is today's text.

## For Ev

1. Is a path one chain in a space of its own, where a written point is a place, a bend is written by places or by an angle and a side, a side is a direction, and "left" is left in plan, so a flat path is written as it is today?
2. `Outline`, as asked.

The PR should withdraw its two arguments against points in space.
