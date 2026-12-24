---
id: a-ray-past-a-curved-edge-is-read-as-meeting-it-where-only-a-lower-bound-lies-in-the-band
kind: issue
title: a ray past a curved edge is read as meeting it where only a lower bound lies in the band
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P1
cost: E
---


## The finding

`geom::Foot::on_carrier` reads a point off a carrier on a lower bound of
its distance, and on it on an upper one, the gap at the foot. Where the
gap is decided past the band and the lower bound lies in the sliver, its
refusal is the lower bound's (`Unread::then`).
`edge_gap::Reach::on_carrier` took any refusal in the band for a ray that
meets the edge. So a ray that passes an edge farther off than K·ε was
read as meeting it, at `f64` too.

## Where it happens (2026-12-24, ε 1e-9)

By `curved_edges::passes`, rays at sixteen turns about three places:

| the carrier | read as met past the band |
|---|---|
| a line, a circle | never: the two bounds agree |
| an ellipse 2:1, 10:1, or 1 mm by 10 µm | not at 10.5 ε or beyond |
| an ellipse 1 by 3.2e-6 | at every distance tried to 100 ε, and to 1000 ε beyond its vertex |
| a spiric, five cuts of a torus 2 by 0.5 | 10.5 ε on an edge with ends, 15 ε on a closed one |
| a cubic spline | 10.5 ε |

- **An ellipse's bound is not loose by the ratio of its axes.** To first
  order it is the distance. It falls short where the distance nears
  `b²/a`, the least radius it bends by. By its closed form a 2:1 ellipse
  of a metre is misread to 10.0000003 ε and a 10:1 one to 10.000005 ε. At
  ε 1e-6 a 10:1 ellipse of a millimetre is misread to 15 ε.
- **A spiric's is loose to first order**: it is the greater of the
  distances from the plane and from the torus.
- An edge with ends is safer because `Span::read` walks the span itself
  before it refuses.

## No wrong side was found

A search over bodies that the doors build (a torus cut by a plane at four
offsets, a rod cut obliquely at three slopes), at `f64`, compared with
the bodies' own equations. The rays pass a spiric or elliptic edge 10 ε
to 16 ε off:

- `point_in_solid`: 38,330 points, 940 of them answered after a ray that
  misread an edge, none wrong;
- aimed rays: 190 answered over a misreading, all `Out`, as they should.

A first search from 10 ε to 100 ε found none in 84,600 points. The likely
reason: an edge met counts half a crossing for each face, and a few bands
off a lone edge that is still the right count. It would be wrong beside a
second edge of the same face, which was not tried.

## The other readers

Searched `crates/` for a reader that takes a refusal in the band for a
point on the carrier (`in_band`, `CarrierEscalation`, `SpanRefusal`,
`.escalation()` on a carrier's refusal). `edge_gap` is the only one:

- `containment`'s `hit`, `edge_join`'s `one_carrier`, `pair_section`'s
  site reading, `MeetFault` and `SiteRefusal` hand the refusal on;
- `curved_edges::passes`' first test, a spline's included, reads only a
  decided off;
- `boolean/reduce.rs`' two read circles, whose bounds agree;
- `side_reader::aimed_ray` asks `in_band` of a gap between two crossings,
  one margin and no bound.

What the search could not match: a reader that decides on `Foot::gap` or
`Curve3::clearance` itself, with no refusal between.

## Closed

An edge is met only where the gap at the foot is not past the band. Held
by
`curved_edges::straddle_rows::an_edge_past_the_band_is_met_on_no_kind_of_carrier`.

**What it costs**: such a ray is set aside, and another answers. `sweep`'s
`a_ray_beside_a_shallow_spiric_edge_is_read_by_the_span_walk` pinned 16
of them as read. Each passes the edge past the band, by 10.16 ε to
10.61 ε (measured on the curve), and none was set aside before only
because the lower bound read as the edge met.
