---
id: a-spline-through-a-cones-apex-is-answered-on-one-nappe-reading
kind: issue
title: A cone face whose spline edge crosses nappes is answered; its review should try a body that breaks the nappe reading
status: open
opened: 2026-12-23
priority: P3
cost: E
---

EMBEDGATE and INSIDE built the same change at once: `ruled_face_region`
(`crates/topo/src/ruled_region.rs`) reading a spline edge on a cone.
INSIDE's PR 9891 (`inside/ruled-face-spline-bounds`) lands it. EMBEDGATE's
branch, `embedgate/cone-spline-region`, stays pushed with no PR. This row
hands over what that branch has and 9891 does not.

## A question for 9891's review

EMBEDGATE's branch gave a face no region where a spline edge's cover was
not decided to lie on one nappe, so a spline that ends at the apex,
crosses it or comes near it refused `PartialConeFace`. 9891 answers there.
Its argument is that only the answer "outside", for a point on a nappe no
edge rises onto, rests on the nappe reading
(`RuledFaceRegion::rises_onto`), and that a path's crossing needs no word
from it. The review should try a body that breaks this: a cone face whose
one spline edge runs through the apex onto both nappes, asked at points of
each nappe near the apex and at each point's image through it.

## A row to take

`germ_sphere_no_crossings::a_cone_disc_inside_a_spline_places_its_middle`
(`crates/sweep/tests/`, on EMBEDGATE's branch) asks the embedding walk's
own door, `cell_region::station_region`, of a cone face that is a disc
inside one closed spline: the disc's middle is in it, a point past the
disc is out, and so is the middle's image through the apex. No row of 9891
asks that door. On 9891's head `47b1c9146f` it passes (7 s, ε 10⁻⁹), and
so does the branch's `a_ball_scraping_past_a_cones_apex_subtracts` (31 s),
which 9891's own ball rows cover. At ε 10⁻⁶ the disc's lens refuses
`PierceCurvature`, and the row pins that.

## The two agree where both measured

A cone less a ball of radius 0.05 whose section passes `d` from the apex,
ε 10⁻⁹: both build at `d` of 3·10⁻³, 10⁻³ and 10⁻⁴ and refuse
`RayExhausted` at 10⁻⁵. On both, the two conical hollows of
`a_cone_cavitys_cap_holds_across_its_hyperbola` read `Embedded` and the
tilted rod's four ops answer every point asked.

Found by EMBEDGATE, 2026-12-23.

- 2026-12-24 — P3, from P3, no cost: the band stands. PR 9891 is merged, so what is left is the row on `cell_region::station_region` and the two-nappe body.
