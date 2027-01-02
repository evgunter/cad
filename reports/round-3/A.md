# Designer A, round 3

**Recommendation: the fully 3-D path. I leave the flat stretches.** Confidence: likely.

## The argument that decides it

**In a plane a bend has two sides, left and right. In space it has a whole circle of them, and a written direction names one.** "Bend 90° at radius 30 *toward +z*" is complete. It needs no current plane, no step that turns the plane and no second drawing. So a path in space is PATHS with points and directions of space, where a *side* is a direction. The walk still holds what it holds today: a position and two bearings.

## The design

The path has one 3-D coordinate system of its own. It starts at the origin along +x.

```text
.line(100) .tangent().arc_to(Sweep{r 30, toward +y, 90°}) .tangent().line(80)
           .tangent().arc_to(Sweep{r 30, toward +z, 90°}) .tangent().line(60)
```

| Step | In space |
|---|---|
| `line`, `.tangent()`, `.cusp()`, `line_to(p)`, `.toward(d)`, line to a written coordinate | one meaning, unchanged |
| arcs `End{p}`, `Via{q, p}`, `arc_onto` | one meaning: their data already fix the plane |
| arc `Center{c, p}`, `ellipse_to` | the points fix the plane. Winding becomes the short or the long way round. A half circle refuses, and `Via` writes it |
| `Sweep`, `ArcLen`, `Radius`, `Bulge`, `.turn(δ)` | the side becomes a direction. `Bulge` and `.turn`, whose sign was the side, gain one |
| `.angle(θ)` | none. `.toward` or `.turn` says it |
| `fillet` | two lines in space seldom meet, so the corner is written: toward `c`, round by `r`, then toward `q` |

A side is the half-plane from the path's tangent that holds the written direction, so the direction need not be square to the path.

**Places and turns are forms of one step** (`[recipe.forms]`). A side is written as a direction, or as *the side of an earlier bend, named by its step and turned by φ about the path*. The second is a bending shop's rotation, and is the flat stretches' angle. Corners with radii are the shop's XYZ table.

**What can be written wrong:** a side along the path itself, a half circle by its centre, and a fillet against an arc that lies in another plane. Each refuses by name at its step.

## The other questions

- **§1b holds over the whole path.** A shared point is one place, a shared direction is parallel, and a leg to the entry arrives there. No scope smaller than the node is needed.
- **What joins later.** A spline through points, and a path drawn on a frame that reads `Point` poses, take the coordinates as they are. A helix leg needs its own data in either design. An arc that leaves a sharp corner out of its plane is **already writable**, because the corner and the arc each name a side. So this covers every chain of lines and arcs.
- **A flat path** has zeros in it, and that is the only way to write one. The words stay PATHS' (LQ3), read in the plane for a `Profile` or an `Outline` and in space for a `Path`. Python may offer a flat chain as sugar.
- **`heading` stays**: it says where the path's +y lies in the profile.
- **Viewer**: a person drags a point in a working plane or along an axis. That plane is the editor's tool. A refusal names the step, as now.

## Is the flat-stretch answer a half measure?

**Yes, in its coordinates.** Its angle survives as one form of a side. Its two-number points, each read in a local plane, do not. A curve through points in space has no flat stretch to live in, so it would bring a second reading of points into the same value. The smaller scope and the second way to begin a chain exist only to serve those local planes.

## What moved me

Three facts:

1. A side can be a direction, as above.
2. **The PR's two reasons against points in space are wrong, and the first is mine too.** Where three points are in line there is no bend, and a fillet with no corner already refuses in the plane. And moving one written point moves *no* later written point. That happens when an angle changes.
3. The cost that the PR admits, rewriting points when a bend goes in mid-path, is gone.

## What is lost

- **Drawing each stretch in the flat sketch editor.** This is the real loss: a 3-D point is harder to place on a screen.
- Zeros in flat paths, and the three refusals above.
- PATHS' table must serve two dimensions from one declaration. If it became two tables, LQ3 would be broken, and I would go back to flat stretches.
- DESIGN says a 3-D direction "has no ray form yet" (`[variables.poses]`). This needs one.

## For Ev

1. **Is a path written in space: points and directions of one 3-D system, each bend naming the direction it bends toward?** Beside it, flat stretches: simpler to draw, with a place known only within its stretch.
2. `Outline`, as asked. An outline keeps the flat steps, and a path no longer does.

The PR should withdraw its argument against points. Not checked: how the step table would be made generic.
