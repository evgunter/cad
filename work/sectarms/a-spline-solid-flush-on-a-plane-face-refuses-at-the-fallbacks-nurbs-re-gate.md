---
id: a-spline-solid-flush-on-a-plane-face-refuses-at-the-fallbacks-nurbs-re-gate
kind: issue
title: A spline solid flush on a brick's face refuses half its ops at the containment fallback's NURBS re-gate, before the join
status: closed
opened: 2026-12-14
priority: P0
cost: M
refs: [a-spline-walls-rim-flush-on-a-plane-face-mints-no-carried-arc, the-join-reads-a-spline-implicit-section]
branch: sectarms/flush-regate
pr: 9319
closed: 2026-12-15
---

Filed by the `sectarms/flush-rim-carried` lane (2026-12-14).

## What

With a spline wall's `Side` region carried
(`a-spline-walls-rim-flush-on-a-plane-face-mints-no-carried-arc`),
every run of the flush lofted cylinder that reaches the join builds at
its closed form. The other runs never reach it: they take the
containment fallback, whose re-gate refuses any NURBS face whose box
meets a face of the other operand that the census does not read apart
(`topo::boolean::ops::sphere_extent_scan`, the "NURBS re-gate" loop,
`BooleanError::NurbsExtentUnsupported`). Which runs take the fallback
depends on the op and the operand order, as `BooleanError`'s
`CurvedPairUnsupported` docs say of a cap shared with or stacked on the
partner.

Measured in `sweep`'s `spline_subtract_intersect_census`
(`a_lofted_cylinder_flush_on_a_brick_builds_where_it_reaches_the_join`
pins it), the lofted cylinder of radius 1, height 2:

| placement | builds | `NurbsExtentUnsupported` |
|---|---|---|
| stacked under | O∪B, B∪O | O∩B, B∩O, O∖B, B∖O |
| around, sharing the bottom | O∪B, B∩O, B∖O | B∪O, O∩B, O∖B |
| around, sharing both caps | O∪B, B∩O, B∖O | B∪O, O∩B, O∖B |

The loft prism's flush placements in
`every_op_of_a_spline_operand_refuses_typed_or_builds_right` ("stacked
under, wide", "stacked over, wide", "around, sharing the bottom / the
top / both caps", "a bar under the cap's corner strip", "stacked under,
off one edge") split the same way on main: every run not stopped at the
rim's carry stopped here.

## What it needs

Each of these is an ordinary operation on ordinary geometry (the
band's reasoning on the parent item), and the closed form is known.
Either these runs reach the crossings path and the join, as their
mirror runs do, or the fallback decides a NURBS face that meets the
other operand only along a rim lying in its face. Which of the two is
the question this row has to answer first; the census rows above hold
whichever lands, and the pinned row is re-pinned to all six then.

## Built (`sectarms/flush-regate`)

The second route: the fallback reads a NURBS face as it reads a torus,
cylinder or cone face. The re-gate is retired, and every pair with a
NURBS face on the containment fallback is the section pass's
(`ops::SectionPath::Fallback`, `ops::section_pass_takes`), its sphere
pairs included. The section certificate already reads a spline ×
implicit pair (`section_cert::spline_implicit`) and clears a `Side`
region by W1′: the rim is an edge of the wall lying in the plane face,
so the component is not interior to the wall, and with premise S for
the edges against a spline face it misses both interiors (argued at
W1′ in `section_cert.rs`). Nothing raises
`NurbsExtentUnsupported` any more, and the variant is retired.

Every run of the three placements above builds, `validate_closed`, at
its closed form (`a_lofted_cylinder_flush_on_a_brick_builds_every_op`).

What the re-gate guaranteed is pinned end to end by
`a_spline_cap_pierced_inside_a_partners_face_refuses_on_the_fallback`: a
bumped NURBS cap poking through a brick's bottom face, or into a ball
(sphere × NURBS), in a closed loop interior to both faces, refuses
`FallbackExtentUnsupported` under every op, and the same partners held
clear build. A fallback walk that skips NURBS pairs turns it red.

The pyramid-apex pose the re-gate used to refuse now unions to a
kernel invariant:
`work/sectarms/a-pyramid-apex-touching-a-spline-wall-unions-to-a-contact-record-citing-no-decision.md`.

## Closed (2026-12-15)


PR 9319 merged (`4820c3be3f`). The re-gate and its error are gone from
`crates/`, and the pinned row is re-pinned to all six ops of each
placement, as this row asks
(`a_lofted_cylinder_flush_on_a_brick_builds_every_op`). That row passed
at the default ε and at 1e-12 in the 2026-12-20 nightly (run 50585610945, at `3cee88e99a`).
`every_op_of_a_spline_operand_refuses_typed_or_builds_right`, which holds
the loft prism's flush placements, passed at both in
the 2026-12-22 nightly (run 50980679397, at `3787c9bca9`, after PR 7537).

`a_spline_cap_pierced_inside_a_partners_face_refuses_on_the_fallback`
passed at the default ε in the 12-20 nightly; at 1e-12 it was cut off by
the job (SIGINT at 176 s) in that run, and passed in the 12-19 one (run
50448586029). PR 9319's own slow-set job was red on two `topo` rows its
diff does not concern (`the_square_wall_arm_agrees_with_the_traced_section`,
a fuzz row that is still red on main, and
`every_withdrawn_tolerance_stays_withdrawn`).

The pyramid pose this change exposed is closed too (PR 9416).
