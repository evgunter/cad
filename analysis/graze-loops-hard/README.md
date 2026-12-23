# Loops in the sliver at a face's end

`analysis/graze-loopfix/` has only walls that go into the partner's face from
the rim, so no rule that sets a wall aside beside the rim ever acts on it. These
84 cases are the ones where it does: the wall's first row is on the face's end,
or 0.9 ε above or below it, the wall rises from that row, and a closed loop of
the section still lies inside both faces. Each has a twin with no section off
the row. Three ε: 1e-6, 1e-9, 1e-12.

`hardfix.py` (needs mpmath, about 15 minutes) builds the nets at 60 digits,
rounds them to f64, checks the rounded net at 60 digits and writes `cases.txt`
and `truth.txt`. Both files are committed, so nothing needs regenerating.
`hardfix.py K ...` builds chosen cases into `cases.some.txt`.

`main.rs` is loopfix's driver with two changes: it takes the file's name, and
it reads a seventh tab field naming the partner. Build it as loopfix's README
says and run `hard cases.txt K`, K from 0, with `CAD_TOLERANCE_EPS` set to the
line's second field. The first six fields are loopfix's, so loopfix's own
driver reads every `cyl` line unchanged.

## The partners

- `cyl`: the cylinder r = 1 about z. Its face is z in [-1, 0], ending at the
  rim z = 0. The bound is the height z = 0.
- `sphere`: the sphere r = 1 about the origin. Its face is the cap z ≥ 0.9,
  which holds the top (0, 0, 1). The bound along z is the height 1, and the face
  reaches it at an interior point, not along an edge.

## The walls

`row` is the first row's height over the cylinder face's end, in ε.

| name | wall | loop |
|---|---|---|
| `part` | Goes down from the row at slope 1/2 where u ≤ 0.4. Rises from it where u ≥ 0.6: by 0.8 ε over v ≤ 0.225 (never slower than 3.5 ε per unit v), then steeply. The row is on the cylinder. | One band, u from 0.21 to 0.72. Where the wall goes down it is 3.5 to 8 cm below the row and 1.4 cm deep. Under the risen part it lies between 0.27 ε and 0.58 ε above the row, and is T ε deep: T = 100, or T = 0.3. |
| `high` | Rises 5 mm from the row everywhere, tangent to the cylinder along it, goes over and comes back down past the end outside the cylinder. | 1 cm below the end, 2 mm deep. This is the hooked wall of the first round. |
| `lip` | Rises 0.6 ε from the row everywhere over v ≤ 0.2 (never slower than 2.2 ε per unit v on v ≤ 0.125), then goes down 5 cm. The row stands 1e-4 outside the cylinder. | The wall crosses the cylinder inward on the lip, between 0.45 ε and 0.6 ε above the row, and comes back out 1.2 cm down. 1 cm deep. |
| `cap` | A plane patch. Its row is a line in the plane `below` ε under the sphere's top, outside the sphere, and it rises from the row towards the axis. | A circle round the top. `below=0.9`: 1.8 mm, 56 µm and 1.8 µm across at the three ε, and 0.39 ε deep. `below=100`: the control, 44 ε deep. |

`truth.txt` has one line per case, read off the rounded net: `lowest` is the
least φ found (under zero inside a loop), `fence` the least φ on a rectangle
round the loop, `rest` the least φ on the rest of the wall off its first row,
and for a loop `top_over_end_in_eps`, the height of the loop's highest point
over the face's bound.

## What is owed

No answer may clear these loops at the case's ε:

- `part` and `lip` at `row=-0.9`. The loop is inside both faces: its top is
  0.3 ε under the end, the rest centimetres under it.
- `high` at every row. The loop is 1 cm under the end.
- `cap` at `below=0.9` and at `below=100`. The loop is interior to both faces
  and far from every edge of the sphere's face.

`part` and `lip` at `row=0` and `row=0.9` are the same walls lifted by 0.9 ε
and 1.8 ε. There the loop's top stands 0.6 ε and 1.5 ε over the end, so on an
exact reading the section inside the face is an arc that leaves through the
end. I would not call a clear there wrong. But the three rows differ by less
than the band, so an answer that changes between them is worth a look.

Clearing a twin is worth having and is not owed. The `part` twins at T = 0.3
stand within 0.04 ε of the cylinder, so nothing can clear them by a margin.

## What the construction shows

Two limits came out of building these. They say how much the sliver can hold.

- **Under a wall that rises from the row, a stretch of the loop is either
  shallow or the wall is doubled.** Inside the face such a stretch lies within
  0.9 ε of the row's height. For the loop to be deeper than ε there, the wall
  has to cross the partner inward and back outward within that height, so two
  sheets of the wall lie within 0.9 ε of each other. `part` at T = 100 is that
  form: 100 ε deep, sheets 0.3 ε apart. Whether such a wall is a valid face is
  its own question. `part` at T = 0.3 is the form with no doubled sheet, a
  ripple 0.3 ε deep. `lip` is the form that is deep with no doubled sheet, and
  there the wall stops rising after 0.6 ε.
- **Under the sphere's top the loop is never deeper than the row is below
  it.** Every point of the sphere above the row's plane is within `below` ε of
  the tangent plane. So the `below=0.9` loop is wide (√ε) and shallow (0.39 ε):
  at ε it is a touch interior to both faces. It still may not be cleared as
  "off the face", because a touch on both faces is refused today.

## On main

At 47b1c9146, one case a process, three at a time. ε = 1e-6 only so far; the
other two are running and this table will be completed.

| case | loop | twin |
|---|---|---|
| `part` T = 100, any row | refused, a foot point would not converge, 41 s | refused, cell budget, 71 s |
| `part` T = 0.3, any row | refused, `ssi_boundary_strip`, 2 s | refused, `ssi_boundary_strip`, 1.5 s |
| `high`, any row | refused, cell budget, 43 to 46 s | refused, cell budget, 42 to 48 s |
| `lip`, any row | no answer after 9 minutes (still running) | listed, no component, 14 ms |
| `cap` | not yet run | not yet run |

## The second and third batches (cases 84 to 161)

`cases.txt` now has an eighth field, the partner face's range along its axis
(`-1 0`, `-0.05 0`, or `0.9 inf` for the sphere); `main.rs` does not read it.

| family | what it is | rows |
|---|---|---|
| `part-tan`, `lip-tan` | `part` (T = 100) and `lip` with the wall tangent to the cylinder along the row under the risen part | 0, 0.9, -0.9 |
| `pocket` | a slit along the rim: the wall crosses the cylinder inward 0.6 eps below the end and back outward 0.3 eps below it, over 16 % of the rim, and is 1 cm inside the cylinder between. The whole loop is inside both faces and nowhere deeper than 0.6 eps under the end | -0.9 |
| `two` | a wall with a lip at each end of a cylinder face `-0.05 <= z <= 0`; the loop's top is 0.34 eps under the upper end and its bottom on the lower | -0.9 |
| `round` | a loop at z = -0.02 round a patch of the wall that stands on the end | -0.9 |
| `lip2`, `two2` | `lip` and `two` with one critical point (g is an ellipse in (u, v)), so that a sweep can finish | 0, 0.9, -0.9; -0.9 |

`pocket` is the third limit of the construction: a loop wholly within the
sliver, bounding a pocket of any depth. The wall is then two sheets 0.3 eps
apart, and the partner's rim edge passes within eps of the wall along the
whole loop.

## On the set-aside rule (graze-form-B at 98cc45963, the stage alone)

`runB.sh` and `summB.sh` are the runner and the summary; 120 s a case for the
first batch, 150 s for the rest.

| family | loops | twins |
|---|---|---|
| `part`, `part-tan`, rows 0 and -0.9 | declined at the patch step (an at-end cell that is not regular beside a live one), all three widths, 17 to 85 s | the same |
| `part`, `part-tan`, row 0.9 | declined `Floor` before the sweep, or no answer | declined, or no answer |
| `high` | declined `Enclosed` at the loop's own cells; the rim's cells all set aside | **clear**, 1 to 2 s |
| `lip`, `lip-tan`, `cap`, `two`, `round` | no answer (in the sweep, before the patch step) | no answer |
| `lip2`, `two2` | declined `Enclosed` at the loop's own cells, 3 to 9 s; no cell was at the end (the row is off the partner), so these do not make the rule act | **clear**, 0.1 to 0.2 s |
| `pocket` | **clears** (12 at-end cells, none live), 3.5 to 4.3 s, at all three eps | clear |

`pocket` is cleared by the rule as worded, not by a missing check: every cell
the loop touches has its height at the end decided Zero. The partner's rim
circle against the same wall refuses (`Unsettled(Floor)`, 0.4 s), and answers
"no meetings" on the twin; so the boolean is refused by the edge's read and by
nothing else.

## The attacks on the patch and border step (files of their own)

Each has its generator, `cases.<family>.txt` and `truth.<family>.txt`, in the
format of `cases.txt`. `runH.sh` and `runP.sh` run the prototype on them; the
answers are in `results/`. All on graze-form-B at 98cc45963 with one local
change (its early exit returns nothing when the rim point is itself inside the
face), which changed no answer.

| family | what it is | the stage |
|---|---|---|
| `hook` | `lip2` with the loop's top brought to v = 0.03 … 0.0001, inside the cells that touch the row; the wall rises from the row for v < 0.2 and hooks down 3 to 5 cm | loop declined `Enclosed`, 3 to 4 s; twin clears. No cell is at the end: the row's cells are regular while still wide |
| `peanut` | the same with a waist in the sliver (a saddle of phi, phi decided there) | loop declined at the patch step, an at-end cell that is not regular beside a live one, 13 s; twin clears |
| `pocketd` | the pocket with its loop's bottom d eps under the end, d from 0.3 to 20, at three widths along the rim | widest: clears for d <= 0.9, declined `Enclosed` from d = 1. Narrower: declined at every depth |
| `seam` | a tube closed in u through the cylinder's wall 0.3 under the end; the loop runs round the tube, across the seam | **clears**, 0.06 s; no at-end cell. The row to turn from clear to declined |

- The row test (`rises()`: the row at the end and the wall's height increasing
  over the cell) never set a cell at the end that the hull of the cell's
  heights had not: 0 cells in every case that finishes.
- The partner's rim edge against the `pocketd` walls refuses at every depth
  through 11 eps (at 1e-6; through 20 eps at 1e-9 and 1e-12), and answers "no
  meetings" on the twins. No depth has the patch set aside and the edge clear.
- A patch joined to a live cell only at a corner is joined: both unions use
  closed rectangles, and the border tested is then the corner point.

## Not done

- The loop's truth is sampled (a 49 × 49 grid in a box round the loop, each
  zero crossing bisected), as loopfix's is. It is not an enclosure.
- No case has a first row that is partly on the cylinder and partly off it.
- No case has a patch that joins the rectangle's edge only on a side that does
  not bound the wall's face, other than `seam`; none has a corner-only join.
- Main's readings are not taken for the second and third batches.
