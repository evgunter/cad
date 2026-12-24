---
id: a-torus-corner-whose-shared-edge-is-a-section-row-is-read-by-no-corner
kind: issue
title: A torus face's corner whose shared edge is a section row is read by no corner, narrow or reflex, where the next edge is a row or a parallel
status: open
opened: 2026-12-24
priority: P1
cost: M
refs: [a-drums-cylinder-seam-and-its-edges-with-a-moved-donut-refuse-departure-untraced, a-torus-corner-of-a-section-row-and-a-spiric-wall-at-a-reflex-angle-is-read-by-no-corner, a-torus-face-is-stuck-at-a-vertex-of-its-section-with-a-plane]
---


## Finding

From the torus-line lane (2026-12-24), on
`ellipse_torus::a_torus_crossing_the_rim_builds_every_op`, on main at
`99f141d992` or later with PRs 10151 and 10383 in, f64, ε 1e-9, depth 40,
65,536 pairs. Seven of its eight bodies refuse, each on cylinder/torus or
plane/torus pairs across a section spline. No torus/torus pair refuses there
any more. The bodies are a drum cut aslant, against a torus that crosses the
cut's rim. At each vertex the wall, the cut and the torus meet.

Angles computed from the surfaces, at the vertices:

| body | op | the torus face's corners | its reading there |
|---|---|---|---|
| corner, 1 mm deep | `A ∪ B` | 352, 352 degrees | `Structural` |
| | `B ∖ A` | 352, 352 | `Structural` |
| | `A ∩ B` | **8.1, 7.7** | `Local` to the floor |
| | `A ∖ B` | **8.1, 7.7** | `Local` to the floor |
| ring about the axis | `A ∪ B`, `B ∖ A` | 338.5, 201.5 | `Structural` at some, a run at others |
| | `A ∖ B` | 158.5, 21.5 | the row alone; the plane is `Structural` |
| | `A ∩ B` | 158.5, 21.5 | `Embedded` whole |

- **On the corner body both of the torus's edges are section splines.** So the
  corner of two rows is read neither reflex nor convex.
- **On the ring the next edge is a parallel** (the wall is coaxial with it).
- **The wall is `Local` at the same vertices** on the corner body, at every
  depth. Its corner there is a section row and the rim's ellipse, at 174 or
  175 degrees outside the torus and 5 or 6 inside. The drum's own body does not
  show this: there the wall reads its row alone.
- **The cut is `Structural`** at both vertices of `A ∩ B` on the corner body.
  Not traced.

On `B ∖ A` of the ring, cells at two more vertices, 14v1 and 22v1, read both
faces, each by a run on past the vertex, and still split to the floor. That is
two runs past one shared edge, not this.

## The common part

A projected row has no form past its vertex: its spline's domain is the edge's
own span. So a reading that runs the shared curve on past the vertex has
nothing to run it on by. This is the same in the drum's row, in the row for a
spiric beside a section row, and here.

**What one reading could do**, checked on paper to first order only, at these
four vertices and the drum's two: run the shared row on past the vertex along a
ray chosen in the chart, and sign it by the partner's carrier.

- *Convex corner:* one piece. The ray lies past the next edge, so the piece
  holds the face. The face's own edge leaves the carrier by a sine of 0.08 or
  more here.
- *Reflex corner:* two pieces cut by the ray, the second a quadrant with the
  vertex alone for its zero, parted by a plane through it. Best worse-margin
  over the ray: 0.09 to 0.75 on the ring, and only **0.03 to 0.04 at 352
  degrees**, where the ray must lie within a few degrees of straight on. A
  third piece may be wanted there.

The second piece needs the partner presented, so on the corner body's reflex
ops the wall's corner has to be read too. No code was tried.
