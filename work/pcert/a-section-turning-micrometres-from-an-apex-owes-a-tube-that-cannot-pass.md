---
id: a-section-turning-micrometres-from-an-apex-owes-a-tube-that-cannot-pass
kind: issue
title: A plane section of a cone whose vertex stands within the tube's moat of the axis refuses to certify: a needle's cut and a parabola under 0.3 mm from the apex
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Filed by `shell/open-conic` (2026-12-24).

A plane × cone section states the bounds that retire the uniqueness tube
(`crates/geom-brep/src/intersect/section_bounds.rs`, `tube_bounds`) where
its floor on `sin θ` leaves a moat round the carrier that no point within
ε of both surfaces can enter. The floor's moat is some tens of ε over
`sin²θ` wide, so an arc whose vertex stands that near the apex states
none; the tube is then owed and its probe is silent there too
(`DescriptionUncertified … AnalyticRung3(Tube(ProbeSilent))`).

Witnesses, ε 1e-9, each a cone a metre high:

- half-angle 2°, the plane 1° off the axis, its nearer vertex 2 to 6 µm
  from the axis; 5° at 2.5°, 3 µm. Eleven of the 96 moved placements of a
  table of half-angles 2 to 80° by four heights, and none at 10° and
  wider;
- a half-angle of 1°, any plane near the axis;
- a parabola whose plane passes the apex within 0.01 to 0.34 mm, 63 of
  400 drawn between 0.01 and 100 mm.

**At 45° too, nearer in** (2027-01-02, CPAIR): a cone a metre high and a
metre in radius, cut parallel to its axis and 0.1 µm off it
(`cone_join_lane`'s `near_axis(1e-7)`). Every op in both orders builds as
placed, and is refused once turned and moved (`askew()`), at ε 1e-9 and at
1.37e-12. `tube_bounds` states the bounds as placed (`sin θ` floor 0.707) and
none once moved: at 1e-9 the ε-overlap may reach the moat, and at 1.37e-12 no
point of the section is certified within the moat of the carrier's point. At
ε 1e-9 a cut 1 µm off reads both ways.

At ε 1e-6 the same parabola (`cone_join_lane`'s `near_apex_parabola`, plane
`w` from the generator, vertex at about `w/2`) builds at `w` 50, 20 and 10 mm,
fails at rest once moved at 5 mm, and is refused at 3 and 2 mm. The row
`a_parabola_near_the_apex_builds` asks no `w` under 1e4 ε.

What the floor reads is the surfaces' angle at one point, against a moat
the same all along the arc. Near an apex both change as fast as the point
moves, so a moat scaled to the point's own distance from the apex is what
would tell these apart.

P2: a typed refusal with a way out (move the cut off the apex), on parts
whose feature there is micrometres wide.
