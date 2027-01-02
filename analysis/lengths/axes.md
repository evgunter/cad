# Axes: what the second PR builds

The rule is ERROR-DESIGN E3. This says the words, the two readings and what
moves. `plan.md` has the order of the PRs.

## 1. The words

| A document writes | The file holds | The number |
|---|---|---|
| `offset(p, from axis of a)`, `p` a vertex or a point pose | `Offset { of: Cell(p), from: a }` | how far `p` stands from the line |
| `offset(project(x, onto axis of b), from axis of a)` | `Offset { of: Project { of: [x, …], onto: b }, from: a }` | how far the stretch of `b` beside `x` stands from `a`'s line |
| `min distance(axis of a, axis of b)`, or a point and an axis | `MinDistance { a, b }` | how near the two endless lines pass |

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
- *So a second verdict*, and it is a length: how far the place where the lines
  pass closest stands from the middle of each part's stretch, `x/sin`, is decided
  less than the run's rounding reach (`tolerance::rounding_reach`, `R`), past
  which a position is known to no better than ε. Past it the measure refuses,
  says how far off the place is, and offers the offset of a projection.
- **Against the kernel's `AxesMeet`.** It is decided on the same gap, so it has
  the same error. A crossing of two rods of radius `r` needs their surfaces to
  meet, so the axes stand up to `2r` apart and the place up to `2r/sin` off. The
  measure refuses past `R`, 2,500 km at ε 1e-9. So at 2,500 km a strut's lean is
  4e-8 for `r` 50 mm and 8e-5 for `r` 100 m.
- *The union refuses long before that.* Two rods that lean and cross, joined:

  | radius, length | keeps its `AxesMeet` rows at | refuses at |
  |---|---|---|
  | 0.05 m, 1 m and 0.1 m | 1e-2 | 1e-4 and every lean tried below it |
  | 0.5 m, 1 m | 1e-2 | 1e-3 and below |
  | 10 m, 20 m; 100 m, 200 m | not tried above 1e-3 | 1e-3 and below |

  Nearly all of them say "where the surfaces of a face of each solid meet is
  undecided". So no row that the kernel keeps today is one that the measure
  refuses. When the union reads leaner crossings, `AxesMeet` has to ask the same
  question of the place where it decides, or it will rest on rounding.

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
  `min_clearance` does. One over two cylinder faces loads, and its measure
  refuses when it is evaluated. No converter: of the committed files, three hold
  a measured `Distance`. One is over two flat faces, one is kept in a form that no
  build reads any more, and `crates/pncad/tests/plate_param.pncad` was over two
  bores and is written again from its test.
- Not in it: stretches as `min` or `max` (their ends need bounds from both sides,
  REFS' PR 11359), a round face from an axis, and parts as operands of
  `min distance` (PR 4).

## 5. Rulings

1. The second verdict is within the item, as a length and not as a bound on the
   error.
2. Both `min distance(p, axis)` and `offset(p, from axis)` exist. They read one
   number, since a point is its own extreme.
