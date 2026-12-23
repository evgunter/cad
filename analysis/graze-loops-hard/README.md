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

## Not done

- The loop's truth is sampled (a 49 × 49 grid in a box round the loop, each
  zero crossing bisected), as loopfix's is. It is not an enclosure.
- No case has a first row that is partly on the cylinder and partly off it, and
  none has a wall tangent to the cylinder along the row under the risen part of
  `part` or `lip`. If a rule only sets a cell aside when it can do nothing else
  with it, these cases may not make it act; say so and I will add the tangency.
