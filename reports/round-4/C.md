# Round 4, designer C

**The design: PATHS as it stands, read in one space.** Points and directions are of the path's own 3-D space, and a bend goes *toward a direction*. No step leaves, no step is added, and the walk carries nothing new. Confidence: likely.

```text
turns:   start(O).angle(0).line(100)
           .tangent().arc_to(Sweep{30, Left, 90°}).tangent().line(80)
           .tangent().arc_to(Sweep{30, toward +z, 90°}).tangent().line(60)
places:  start(O).toward(A).fillet(Ahead, 30, along(A→B))
           .tangent().fillet(Ahead, 30, along(B→C)).tangent().line_to(C)
         A = (130,0,0)  B = (130,140,0)  C = (130,140,90)
```

`A→B` is the pose at A facing B. On a bender's sheet the second bend is *the first bend's side, turned 90°*: also +z.

## 1. Which way a bend turns: a direction suffices

A's primitive wins. B's plane and my carried left are a fourth thing for the walk to hold, and PATHS §2 allows three "and nothing else". To know it, a reader must run the whole path in their head. The forms of the one direction:

- **written**: `+z`, or components;
- **`Left`, `Right`**: level, as seen from the path's +z. They depend on the travel direction alone;
- **an earlier bend's side**, named by its step, a read as §1b has for `Heading`;
- any of these **turned by φ** about the path.

| Test | Direction | B's plane | My carried left |
|---|---|---|---|
| Bender's sheet | earlier side, turned φ | native | native |
| "Then bend up" | `+z` | work out φ | work out φ |
| After a bend by places | works | no plane | works, but hard to know |
| Setting off along z | name a direction; `Left` refuses | works | refuses |
| Earlier bend edited | `+z` stays up; a named side follows its bend | follows | follows, unseen |

Only the direction lets the author choose in the last row.

## 2. A flat path

It is today's text. A place is the path's origin moved by slides, so a flat one has two and no zero is written. Every word keeps its meaning. `heading` still says where the path's first left stands on the section.

## 3. Step by step: none leaves

| Step | In space |
|---|---|
| `line`, `.tangent()`, `.cusp()`, `line_to`, `.toward`, `End`, `Via`, `arc_onto` | unchanged |
| `line_to(AtX)` | runs to a plane; `AtZ` joins |
| `.angle(θ)` | a level direction |
| `.turn(δ)`, `Sweep`, `ArcLen`, `Radius` | toward a side; the sign, or `Left`/`Right`, is the level one |
| `Bulge` | bulges level from its chord; its side may be written |
| `Center`, `ellipse_to` | the points fix the plane; winding is as seen from +z |
| `fillet` onto a line | kept; lines that do not meet have no corner, and refuse as parallel ones do |

I give up dropping `Bulge`, replacing winding, and a fillet *at* a point. PATHS says that `along` may use the corner as its point, so the places spelling above already exists, and its lines meet by construction.

## 4. One table

Yes, by reading and not by trial. `transition_table!` (`path/program.rs`) declares state, verb, kernel function and next state, and none of those names a dimension. The payloads do (`Point2`, `dx, dy`, `ArcSide`), so the rows become generic over the space.

- **Shared:** the states, the verbs, the junction check (a turn's sine times a lever needs two directions and no plane), and the flat constructions, since every piece is flat once its plane is known.
- **Twice:** the payload types, and finding a piece's plane, which outlines and profiles have given.

## 5. Too complex?

| Beyond a flat path | Fully 3-D | Flat stretches |
|---|---|---|
| To learn | a third coordinate; a bend may name its direction | turning the plane; coordinates restart; nothing earlier can be named |
| Cannot say | – | where it ends |

Two against three. The real cost is placing a 3-D point on a screen.

## 6. Left to the build

- out of the flat, a half circle by its centre, and a winding in an upright plane: refuse. A path written flat keeps both;
- `heading` for a path setting off along z, which has no level left: refuse, and ask for other axes;
- a fillet against an arc in another plane: refuse;

Each refusal can later become an answer. The text itself must hold: one space, points are places, a bend goes toward a direction, and a 3-D direction may be written by components (DESIGN has no such form yet).

## For Ev

1. **Is a path one chain in one 3-D space of its own, written in today's steps, with each bend free to name the direction it goes toward?** Withdraw the PR's two arguments against points.
2. `Outline`: unchanged.
