---
id: a-turned-seam-of-two-bands-near-tangent-is-refused-by-validate
kind: issue
title: "blend: a fillet round a nearly straight corner builds, and validate_geometric refuses the body where it is turned"
status: closed
opened: 2026-12-26
closed: 2026-12-29
priority: P1
cost: M
refs: [11084, 11184]
---

A flat face's rim turns by a small angle at a corner where one side is an arc,
the rim alone is filleted there, and the body stands turned in space. The
fillet hands a body back, and `validate_geometric` then refuses it: *an edge's
stored curve does not certify against its faces: its faces meet too nearly
tangentially to decide at this tolerance*. The same body in place is valid. A
person meets it at whatever reads the body next, and not at the fillet.

**The witnesses** (the review of PR 11184; main has the fault too). Outlines
as (x, y; bulge):

- the plate `(0.745119, -0.279685; 0.181496) (0, 0; 0.530816)
  (-0.248389, -0.369601; 0) (-1.6, -1.6; 0) (1.6, -1.6; 0)`, its top rim
  filleted at 0.06686. The least turn is 0.0031 rad;
- the foot of a boss over `(1.2, 0; 0) (0.017709, 0.751335; 1.663862)
  (0.159567, -0.491373; 0)`, filleted at 0.08622. The turns are 0.16 and 0.19
  rad.

Their radii in full are 0.06685792471129767 and 0.08622008027813467 (seeds
50434 with `HARD=1`, and 2068, of `rp.py` in
`analysis/review/round-corner-patch-all/`, branch
`band/annulus-beside-mixed-review`).

**It takes a fillet and then the turn.** A document carves in the body's own
frame and places the result, so what certified in place is read again turned.
Where the body is turned first the same reading refuses `SeamUnread` instead,
and no body comes back.

**The cause** (2026-12-29, on main at `d19d63c004f`). The certificate of a
seam between two analytic surfaces boxes it along the world's axes
(`ssi::certify`'s `probe_tube_analytic` and `cube_ends`). A spline wall
against an analytic partner is read in the pair's own frame
(`ssi::enclose::Seat`), and this pair is not. Near tangent the crossing angle
is small against the boxes, so how they lie decides it:

- the plate, filleted in place and turned in its own plane by steps of 15°,
  is valid at 0, 90, 180 and 270° and refused at the other twenty;
- in 40 random poses it is refused in all, and moved without a turn, up to 100
  away, in none;
- the foot is refused in 1 of 24 turns in its plane and 1 of 40 poses.

The rim's tangent at the plate's corner lies along x, so in place its seam
lies along the axes. A part turned on the table is enough to lose it.

**What would close it**: the analytic pair and its carrier written in a frame
of their own before they are boxed, as the spline's is, so that a turn of the
pair moves the reading by its rounding alone.

## Closed

An edge at rest between two analytic surfaces is read along the world's axes as
before, and where they do not prove it, again in a frame of the pair's own
(`ssi::certify::SeatedPair`): the section's tangent and the two gradients'
common line, at the place where the two are nearest parallel. Either reading is
a proof, so nothing that certified is lost.

Both witnesses are held turned by `crates/sweep/tests/band_turned_seams.rs`, the
plate at six turns and the foot at every 15 degrees, and the seam alone by
`a_seam_near_tangent_certifies_at_every_turn` in `geom-brep`. What still turns
on the pose is `a-seam-nearer-tangent-than-three-thousandths-certifies-only-at-some-turns`,
and the march's own tube is SSI's
`the-marchs-tube-boxes-an-analytic-pair-along-the-worlds-axes`.
