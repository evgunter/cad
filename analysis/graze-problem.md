# The problem

The interior-loop guard (`crates/topo/src/boolean/section_cert.rs`)
proves, for each pair of faces of two solids, that no closed loop of
their section lies inside both faces unseen. On some valid booleans it
refuses because of a contact that is on the surfaces but not on the
faces.

Klein walls 3 and 4 in the demos are the known cases. A cylinder's face
(the neck, radius 0.275, z from 2.58 to 3.00) ends at a rim, and a spline
wall (a quarter of a loft) starts from that same rim, tangent to the
cylinder there. Of the pair A 4v1 / B 3v3 on wall 4:

- The section is asked of the whole cylinder and the wall's whole knot
  rectangle (`classify_known`'s `spline_implicit` arm).
- The boundary pass returns `BoundaryGraze` on the wall's side U high at
  v = 0.0068733, slope margin exactly 0. That is z = 3.053, past the
  cylinder face's end. It is mapped to `Pinched { ssi_boundary_crossing }`,
  which the guard reads as a tangency and refuses (R-tan), in about
  0.15 s, before the interior sweep runs.
- It refuses alike at eps 1e-6 and 1e-9. 16 such pairs on wall 4 do it.
- Union and subtract ask the same section, so wall 3 is expected to stop
  at the same reading. That is inferred, not yet run.

Sampled in f64 (4000 x 61 points), not proved:

- off the shared rim, no wall point comes within 5 cm of the neck's face;
- beside the rim the wall lies almost on the cylinder's surface: within
  0.35 mm of it up to z = 3.06, and within 1.5e-7 m at the crown;
- the wall leaves the rim's plane z = 3 at first order: at v = 0.001 it
  already stands 5.9 to 9.4 mm above it, and the neck's face lies wholly
  at z <= 3.

What the text in force says:

- `docs/DESIGN.md` [one-way.readings]: "the rule is that no closed loop of
  the section lies inside both faces" (Ev, PR 5990). The same clause
  forbids a second method reached because a first declined, and lets one
  reading have several stages, always run together, that prove one rule.
- `crates/geom-brep/README.md` C5: a pair of a spline face and an implicit
  surface "decides its tangency and coincidence once, in its
  classification, on the composite phi = f of S over the NURBS face's knot
  rectangle, before any march, and every reader reads that verdict" (Ev,
  PR 6121; read the thread). C3 on the boundary pass: "refuses a graze by
  name".
- `section_cert.rs`'s module docs (code docs, not ratified): the evidence
  lemma L1, the witnesses W0 to W4, and "A touch", where some touches of
  the carriers are already cleared by lying outside a face.

So the guard's rule is about faces, and the verdict it reads is about
whole surfaces. The refusal is never a wrong body; it is a valid part the
kernel will not build.

**What needs deciding:** what the guard should read for a pair whose
surfaces graze or touch somewhere that is not on both faces, and what
that means for the text above.

What any answer has to hold: a pose with a real small loop lying inside
both faces, just off a shared rim the two surfaces are tangent along, must
never be cleared. No such fixture exists yet.

Where to look: `demos/tour/src/klein.rs` (walls 3 and 4),
`crates/topo/src/boolean/section_cert.rs`,
`crates/geom-brep/src/ssi/boundary.rs`,
`crates/geom-brep/src/pair_section/spline_implicit.rs`. PR 9891's branch
`inside/ruled-face-spline-bounds` carries wall 4 as far as this refusal.

## Added 06:00Z, 2026-12-23: measurements, sent to all three designers alike

Wall 3 is traced: it stops on the same pair and the same graze
(`BoundaryGraze`, side U High, v = 0.006873, z = 3.052) at eps 1e-6 and
1e-9. Behind the graze there is a second refusal: run on its own, the
interior sweep declines at the shared corner (u = 1, v = 0, z = 3), at the
first floor cell it reaches.
