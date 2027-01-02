# Round 3, designer C

**Recommendation: go fully 3D.** A path is one chain in a space of its own. A written point is a place in that space, and a bend may instead be written by which way and how far it turns. I leave flat stretches. Confidence: likely on the form, unsure on details marked †.

**What decides it: an author mostly knows a bent tube by places, where it turns and where it must end, and flat stretches cannot hold one past the first turn.** The author must work the legs out and write those. That is a derived number in place of the meant one (`[intent.stored]`). My round-2 rule, that a written point is a place in the part, is met better by one space.

## Two arguments in the PR are wrong

Both are against corner points, and both began in my first report.

- **"The plane is not stated where three points are in line."** There is no bend there, so none is needed. PATHS already refuses a corner with no turn.
- **"Moving one bend moves every later point."** The reverse: moving a corner changes the legs beside it, and every other place stays. That is why people write places.

## The design

```text
by places:  start(0,0,0) .fillet(at A, 30, toward B) .tangent().fillet(at B, 30, toward C) .tangent().line_to(C)
            A = (130,0,0)  B = (130,140,0)  C = (130,140,90)
by turns:   start(0,0,0).angle(0).line(100) .tangent().arc_to(Sweep{30, Left, 90°}) .tangent().line(80)
            .tangent().arc_to(Sweep{30, Up, 90°}) .tangent().line(60)
```

Both are the same tube, and one chain may mix them.

**1. Steps.** The walk carries a position, two directions, and a *left*: the side direction, carried without turning about the path. In a plane, left follows from the direction.

| Step | In space |
|---|---|
| `line`, `.tangent()`, `.cusp()`, `line_to(p)`, `.toward`, arc by `Via`, arc by end after a direction, `arc_onto` a point and direction | one meaning, as now |
| `.turn(δ)`, arcs by `Sweep` and `ArcLen` | need which way. Today's side, `Left` or `Right`, becomes an angle about the path from left. `Up` is a quarter turn |
| Arc by `Center` | the plane comes from the tip, centre and end. Short or long way replaces winding. A half turn refuses† |
| `fillet` onto a written line | none, since two lines rarely meet. In its place: round the corner *at* a point, *toward* the next |
| `Bulge` | none. It leaves paths and stays in profiles† |

An arc is undefined only where its points are in line, and there it refuses today. `line_to(p)` after a direction can miss by two numbers instead of one, and refuses as now.

**2. Places and turns** are forms of one step (`[recipe.forms]`): each lowers to a leg and its bend's axis. Both are needed. Places reach a port, and turns say "30 to the left, a quarter turn".

**3. §1b** holds across the whole path: arcs about one point are concentric, `Heading` is parallel, and ending at the entry closes.

**4. Later.** A spline through points, a path through `Point` poses, or along edges all need places in space. Here they are further legs or sources of points. An arc leaving a corner out of its plane is written at once, since each bend says its own way.

**5. A flat path** is written as today, `Bulge`, a centre's winding and the line fillet apart. A point is the path's origin moved by slides (`[variables.poses]` allows "moved from another pose"), so a flat path has two slides and no zero.

**6. Document and viewer.** `heading` stays: it says where the path's first left stands on the section. First left lies in the path's xy plane, so a path setting off along z refuses a bend by turns until its left is stated†. The viewer drags points in space or on an axis plane. A 3-D direction by components is needed, which DESIGN marks as not there yet.

## Is the flat-stretch answer a half measure?

**In part, yes.** Its curves are complete but for one case, and its turning angle survives here as each bend's way. Its fresh coordinates would not: once places in space arrive, a path would have two kinds of written point, one local and one not. One would be taken back. That is my reason to change now.

## What is lost

- PATHS is no longer one vocabulary word for word: the steps with no meaning in space belong to profiles and outlines alone. LQ3's junction rules stay shared.
- No flat drawing for the later part of a path, and no "50 ahead, 20 left" as a point.
- Lengthening an early leg leaves later places put, so a following leg reshapes or refuses, as in a flat path.

**If Ev finds this too complex**, flat stretches are sound and exact, with that one doubling to come.

## For Ev

1. **Is a path one chain in a space of its own, where a written point is a place and a bend may be written by place or by turn?** Say plainly that the comment was right, and withdraw the two arguments. Show both spellings above. Flat stretches are the closest alternative: less to learn, but no way to say where the tube ends.
2. `Outline` stands, and more firmly: an outline needs steps that a path no longer has.
