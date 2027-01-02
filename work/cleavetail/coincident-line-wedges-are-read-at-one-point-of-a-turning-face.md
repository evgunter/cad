---
id: coincident-line-wedges-are-read-at-one-point-of-a-turning-face
kind: issue
title: Tier 3′ and the Boolean gate read two coincident line edges' wedges at one point, which a face whose tangent plane turns along the line does not stand for
status: closed
opened: 2026-10-25
priority: P3
cost: M
refs: [tier-3-prime-reads-no-side-between-coincident-curved-edges]
closed: 2026-12-26
branch: sectarms/image-crosses-the-seam
---


Found by review 1 of PR 5529 (branch `restread/coincident-wedges`),
by reading; filed in its fix pass.

## What

`census.rs` `line_wedges` reads each pair of coincident line edges'
material wedges at one point, the middle of the span the two share
(`wedge`, through `face_normal::face_outward_normal_at`). Tier 3′'s
pass 5 (`ee_overlap_sides`) and the Boolean's result gate
(`boolean/ops.rs` `coincident_wedges_disjoint`) both answer for the
whole span from that point.

For a planar face that holds: its sheet at the line is the same
direction all along it. A line can also lie in a curved face along a
ruling: a cylinder or cone, whose tangent plane is constant along a
ruling, and a ruled surface that is not developable (a hyperbolic
paraboloid, a twisted NURBS or loft face), whose tangent plane turns
about the ruling as it runs. On the second kind each sheet turns along
the span, so the two edges' wedges can be disjoint at the middle and
overlap towards one end, where one sheet has turned past the other.
Two arcs of a circle that are disjoint at one point say nothing about
the arcs at another.

## Witness shape

Two solids touching along a ruling `L` of a twisted face: solid A a
lofted block one of whose faces is the hyperbolic paraboloid
`z = xy` over `[0, 1]²`, with `L` the ruling `x = 0`; solid B a
brick whose face lies along `L` in a plane that agrees with the
paraboloid's tangent plane at `y = ½` (`z = ½ x` there) and leans
into A's material on one side of it. Their two edges on `L` read
disjoint at `y = ½` and overlap over the half of the span past it.
With the contact recorded, tier 3′ passes the pair today; the
Boolean's gate passes a result carrying the same two edges.

No shipped door is known to build this; the lofts and NURBS faces
`sweep` builds would be the place to look.

## Owed

The reading answers for the span only where each sheet keeps one
direction along it, which the face's surface can say (a plane, or a
ruling of a developable surface). Elsewhere, either read the wedges
where they could change order (where a sheet of one crosses a sheet of
the other along the span, the roots of one sign along the ruling) or
refuse named, as `TouchUnread::Unreadable` does for a face with no
sheet.

Moved from RESTREAD to CONTACTHOLD on 2026-11-20, by `git mv`, when RESTREAD merged into CONTACTHOLD: RESTREAD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CONTACTHOLD carries.

Moved from `work/contacthold/` to `work/cleavetail/` on 2026-11-25, when CONTACTHOLD closed (`docs/doc-ledger/contacthold-leaves-the-tracker.md`); id unchanged. The cleanup re-read the row against main at `6003877ad` and found it live.

- 2026-12-24 — read again with PR 10752, no code of this row changed. The
  reader here, `line_wedges`, still reads one point. Where a face beside a
  shared CURVED run is a spline's, `census::curved_overlap_sides` now owes
  the second of the two answers above: it proves along the whole run that no
  sheet of one edge meets a sheet of the other, or refuses
  (`census/run_sheets.rs`, `keep_apart`). That proof takes any two edges, a
  ruling of a spline face among them, so it is the tool for this row too. The
  gate reaches it for two straight edges only once their spline faces' normals
  are read: `EdgeAt::line` carries no chart points, so such a pair refuses
  today.

## Closed (2026-12-26)

`line_wedges` reads a spline face beside a straight edge at the edge's stored
image, and then proves the pair's sheets apart along the whole run with
`run_sheets::keep_apart`, or refuses `SheetsNotShownApart`. A plane, a
cylinder and a cone keep one tangent plane along a line in them, and those
are the other faces that the reading takes. The row is
`a_line_pair_beside_a_turning_spline_face_is_proved_along_its_run` in
`crates/topo/src/census.rs`.
