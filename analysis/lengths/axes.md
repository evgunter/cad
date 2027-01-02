# Axes: what the second PR builds

The rule is ERROR-DESIGN E3. This says the words, the two readings and what
moves, before any of it is built. `plan.md` has the order of the PRs.

## 1. The words

| A document writes | The file holds | The number |
|---|---|---|
| `offset(p, from axis of a)`, `p` a vertex or a point pose | `Offset { of: Cell(p), from: a }` | how far `p` stands from the line |
| `offset(project(x, onto axis of b), from axis of a)` | `Offset { of: Project { of: [x, …], onto: b }, from: a }` | how far the stretch of `b` beside `x` stands from `a`'s line |
| `min distance(axis of a, axis of b)` | `MinDistance { a, b }` | how near the two endless lines pass |

- **`from` is an axis in this PR.** A plane, a face and the rest come with PR 2,
  in the same variant. `gap` keeps them until then.
- **`distance` loses its axes**: an axis from an axis, a point from an axis, and
  two cylinder faces. Each refuses and names the form to write instead: at
  insert where the reference is an axis pose, at evaluation where it is a
  cylinder face, whose kind is not known before. A point from a point or a plane
  stays, and so do two flat faces.
- **An axis as `of`, not projected, refuses at insert**, with the projected form.
- `x` is one or more faces, or a body. Each connected piece of them gives a
  stretch, and the stretches keep their gaps.

## 2. The two readings

**An offset of a stretch.** The stretch is `x`'s extent along the line, from its
cover (exact on lines and conics, larger on a spline, which only refuses more).

- *Verdict*: the spread of the distance from the other line over the stretch is
  decided zero. Its margin is `length · ‖d̂a × d̂b‖`, which bounds that spread. It
  refuses up to a factor of 2 in the tilt more than it has to, as E3 allows.
- *Number*: the distance at the middle of the stretch, by length.

**How near two lines pass.** Parallel: their separation. Else the length of the
common perpendicular.

- *Verdict*: parallel where the sine at the session box (1,000 m) is decided
  zero, since the lines are endless.
- **That alone is not enough, and the work item asks only for it.** At ε 1e-9 it
  takes two lines as leaning from 1e-12 rad. For two lines that truly meet,
  `axes.py` measures what f64 makes of the 0:

  | stored apart, across the lean | lean 1e-6 | 1e-8 | 1e-9 | 1e-10 | 3e-12 |
  |---|---|---|---|---|---|
  | 10 mm | 2e-12 m | 1e-10 | 1e-9 | 1e-8 | 5e-7 |
  | 1 m | 2e-10 m | 1e-8 | 1e-7 | 1e-6 | 5e-5 |

  So just past the limit the number is wrong by up to 50,000ε, with nothing to
  say so. The error is about `x·u/sin`, `u` the unit roundoff: the direction of
  the common perpendicular is known only to `u/sin`.
- *So a second verdict*: `x·u/sin`, with its constant, is decided zero, else the
  measure refuses as "too nearly parallel to say how near they pass" and offers
  the offset of a projection. `x` is the stored separation across the lean,
  taken at each face's own middle and not where its carrier is stored.
- **Against the kernel's `AxesMeet`.** It is decided on the same gap, so it has
  the same error. It needs the lines not parallel over the operation's region
  `R`, so its sine is past `ε/R`, and the error is under ε while `x·R < ε²/u`:
  0.01 m² at ε 1e-9, which is two struts 100 mm long and 100 mm apart. Past that
  the kernel's own row may rest on rounding, and the measure refuses to say it.
  *The bound is arithmetic; a row at the edge has to show it.*

**The leaning pins** (10 mm apart, lean 1e-6): `min distance` still reads 0, since
the lines do meet 10 km off, and the report says how far off both parts that is.
The author who means the pins writes the offset of a projection, which reads 10 mm.

## 3. What says a row

| Row | Minted |
|---|---|
| `CoaxialSphere`, `SphereOnTorusAxis`, a sphere's `BatterySupportAxis` | `offset(centre, from axis) = 0` |
| `CoaxialCylinderTorus`, `CoaxialTori`, `BatterySupportAxis` | `offset(project(face, onto its axis), from the other axis) = 0`, in the order that reads; either order is accepted |
| `CrossingCylinders` `AxesMeet` | `min distance(axis, axis) = 0` |

`axes_parallel` and the `coaxial` flag go: the words now tell apart what they
told apart. A lean within ε over the parts can be past it over a longer stretch;
then the longer face's order refuses, and the other one says the row.

## 4. What moves

- Document and evaluation (TALLY), at-rest rows and quieting (ATREST), Python and
  its stub (BIND, PYDOOR), the viewer's measure tool.
- A file that holds a `Distance` over an axis refuses at load by name, as
  `min_clearance` does. No converter: none of the committed `.cad` files has been
  found to hold one, and the PR checks that.
- Not in it: stretches as `min` or `max` (their ends need bounds from both sides,
  REFS' PR 11359), a round face from an axis, and parts as operands of
  `min distance` (PR 4).

## 5. Questions

1. **The second verdict**: the item asks for the session box as the lever. I add
   the refusal above, since the lever alone gives wrong numbers. Is that within
   the item, or does it want a designer?
2. **`offset(vertex, from axis)`** replaces `distance(vertex, axis)`. E3 names
   both as values. I take `offset`, so that one length has one word.
