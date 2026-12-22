---
id: a-boxed-fillets-tangent-seam-refuses-its-touch-hull-at-the-extrude-door
kind: issue
title: A boxed fillet's tangent seam with its plane wall refuses its touch hull (TangentHull) at the extrude door, from a box a millionth wide
status: closed
opened: 2026-12-20
closed: 2026-12-20
priority: P1
cost: H
branch: boxfinish/fillet-seam-touch-hull
pr: 9656
refs: [fillet-side-and-centre-arcs-and-off-axis-hops-record-no-direction]
---

Found by BOXFINISH's side-arcs lane (`boxfinish/side-arcs-record-radials`),
taking the closing test of
`work/boxfinish/fillet-side-and-centre-arcs-and-off-axis-hops-record-no-direction.md`.

**Measured** (`Sym<Interval>`, shipped rules, ε 1e-9). A rectangle
`[0, w] × [0, 1]` drawn along exact axes (`toward`), `w = 2 ± h`, every
corner filleted at `r = 0.25 ± h/5`, validates guided over the box
(`profile`
`a_filleted_rectangle_along_its_axes_validates_over_a_box`, at
`h = 0.01` and `0.1`). Extruded by `1`, the door refuses:

| `h` | refusal |
|---|---|
| 1e-6 | `DescriptionUncertified` on edge `9v1`, `TangentHull` `[−4.0e-7, 4.0e-7]` (the BOXFINISH row's re-take, with the `f64` quarter-angle fixture) |
| 0.01 | `DescriptionUncertified` on edge `9v1`, `TangentHull` `[−4.1e-3, 4.1e-3]` |

At `h = 0` the re-take's fixture builds. The check is `geom-brep` `certify.rs`'s
`tangent_gap_hull_sup`, which runs only on a `TangentIntersection` edge,
and the only tangent surface pairs in this body are each fillet
cylinder with the plane walls either side of it: the edge is a fillet's
straight seam. Its margin is `edge_nurbs::tangent_touch_limb`'s
enclosure of the pair's signed separation over the edge. It reads about
`0.4·h` wide either side of zero: a first-order width. A likely source,
not checked: the cylinder's signed distance at the seam is the tangent
point's distance from the fillet centre less the radius, and a
line×line fillet's start tangent point is the corner moved back along
the leg by the setback while its centre is the other tangent point
moved along the normal, so the two meet only through the registered
tangency (`profile`'s
`a_recorded_radial_points_at_its_own_vertex::sym_identity` says so of
the start radial).

**Not measured:** which of the two signed distances carries the width,
and whether the enclosure reads the edge at `Sym` or through a hull of
its `Bounds`.

**The test that says it is closed.** `sweep`
`a_boxed_filleted_rectangle_keeps_its_fillet_axes`, `#[ignore]`d on this
stop, builds at `h = 0.01` and `0.1`; un-ignore it.

## 2026-12-20: raised to P1 (BOXFINISH orchestrator)

BOXFINISH's P1 `fillet-side-and-centre-arcs-and-off-axis-hops-record-no-direction` is parked on this row: its closing test stops
here and nowhere else. A blocker takes the band of what waits on it
(`work/README.md`).

## 2026-12-20: traced; the fix is a design fork (BOXFINISH lane, boxfinish/fillet-seam-touch-hull)

Measured on main `d86c590da1`, ε 1e-9, the closing test un-ignored, at
`h = 0.01`, with `touch_enclosure` (`geom-brep` `pcurve_cache.rs`) and
`limb2_enclosure_as` (`edge_nurbs.rs`) printing what they read.

- **The edge** is the bottom-left fillet's seam: a line from
  `(r, 0, 0)` along `+z`, `x` read `[0.248, 0.252]`. Operand 1 is the
  plane `y = 0`, operand 2 the cylinder, centre `(r, r)`, radius `r`,
  each `[0.248, 0.252]`; sides `+1`, `−1`.
- **The plane carries none of the width.** Its signed distance reads
  exactly `[0, 0]` on every part.
- **The cylinder carries all of it**, `[−4.06e-3, 4.06e-3]` on every
  part at every round (halving moves nothing). The point's distance
  from the axis reads `|0 − r|` and the radius reads `r`, two enclosures
  of one parameter subtracted in certification arithmetic: `0.252 −
  0.248` per side, the net's divisor adding 1.6%. So it is neither
  spelling through the construction (the start tangent point against
  the centre): it is the reader, the carrier and the surface each
  lifted through their `Bounds` before anything is combined.
- **Limb 2 already decides the same distance `Zero`.** The witness
  limb against the cylinder reads the same enclosure, `[0, 4.06e-3]`,
  and decides `Zero` through its free identity
  (`free_residual`: the line composed into the cylinder's implicit
  form, the carrier parameter free, is the zero form over the box).
  The touch decides the same number as a bare `Interval`, with no
  identity, and refuses.

**Why it stops here.** Reading the separation in the construction's
algebra at this door means either (a) a second `Decide::free_identity`
site, the touch's margin carrying an identity zero where the carrier
lies on both operands (`scripts/gates/free-identity-allowlist.sh`:
"Adding a site is a design decision"; `predicate.rs` "the door's one
caller is limb 2"), or (b) the touch decided from the two witness
limbs' identity verdicts rather than read, which changes C7's touch
clause in `crates/geom-brep/README.md` ("the touch by one signed
reading of the pair's separation ... decided at ε"). Either is a fork,
so nothing is built.

## Closed (2026-12-20, PR 9656)

Decided by three designers in one round (record:
`analysis/design-fork/fillet-seam-touch-over-a-box`), and built:
`edge_nurbs::tangent_touch_limb` returns `TouchMargin<T>`. At an
enclosure scalar it is the enclosure hulled into `T`, carrying as its
identity the carrier's residual against both operands with its parameter
free (`free_residual`, now over a slice of operands, shared with limb 2).
`certify.rs` and `topo`'s `span_witness` decide it as before. The width
at `h = 0.1` is `[−4.70e-2, 4.70e-2]` (±0.47·h; ±0.41·h at 0.01). The
closing test is the only boxed fixture of its kind: no other test that
mints a box reaches a tangent seam whose radius is boxed. `sweep`
`a_boxed_filleted_rectangle_keeps_its_fillet_axes` is un-ignored and
builds at `h = 0.01` and `0.1`.
