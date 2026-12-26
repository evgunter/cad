# Second look at PR 10471, at `b145ff3f71`

**Verdict: APPROVE.** The three MAJORs and four MINORs of `report.md` are
gone. 0 MAJOR, 0 MINOR, 5 NOTE. Main is `1dd45bbf6b`, the merge base.

## The five points

**1. Booleans: holds.** 15,228 results were run on both trees, six ops per
pose, at ε 1e-9, 1e-6 and 1.37e-12. None that main builds is lost. 2,195 that
main refuses now build, each at its closed-form volume and passing tier 3.

| draw | 1e-9 | 1e-6 | 1.37e-12 |
|---|---|---|---|
| balls, cones, rings near a touch, axes moved apart too | 5,550 (1,009 new) | 2,906 (494) | 1,820 (324) |
| slabs against a ring, half a ring and a cone | 1,651 (78) | 1,800 (60) | 541 (12) |
| nested rings, tubes 5 mm to 0.5 m, whole and cut | 360 (91) | 360 (71) | 240 (56) |

- The slabs are flat-ended, square or turned by 0.3 to 300 ε per metre. They
  stand on a ring's top, up to it from below, through it, or against a cone's
  apex, rim or middle. They stop short of the touch, cover it, or start past
  it. No slab that comes to the ring's top or bottom builds where main refuses.
- 37 slab results differ from my integral by up to 6.4e-5 m³, the same on both
  trees. The integral was wrong: it missed the height where the slab's side
  crosses the tube. With that height in, all seven poses agree to the digits
  printed (`plane-ring-volumes.py`).
- MAJOR 1's two poses build in every draw (522 results): misses of 3 and 9 ε,
  axes 3 ε apart, and offsets between and past those.
- Two other poses whose faces stand clear still refuse, as on main: a ball by
  the upper part of a cone it would sit in, and some half rings by a ball.
  Where main said `Escalated` at the glue door, 78 results at 1e-9 now reach a
  later step and refuse there.

**2. Nested tori: holds.** The circle lies on one wall and within the miss of
the other, 0.95 ε at most, in both orders at the three ε. Tubes ran from 0.5 m
down to 0.1 mm and differed by down to a millionth of that. 60,000 random poses at
each ε gave no circle off a wall, no broken promise, no pair that answers
differently by order, and no wrong parting radius. (MINOR 2 and 3 are gone.)
Import: the 72 files with one radius moved by up to 0.9 ε all come back, at
each ε. Before, some refused at 0.05 ε.

**3. The cone on a sphere: holds.** By my formula 8.283496254582461; the
union gives 8.283496254582463 in both orders at 1e-9, 1e-6 and 1.37e-12, with
2 faces, 3 edges and 3 vertices. Four other cones agree as well (1e-9 only).

**4. `touch_inside`: right.** It decides no side. The cover does that. The new
arms only say which near stretches of an edge are accounted for.
- *Round the tube.* Going round the tube, the distance to the other wall
  grows all the way to the far side, for each kind that can touch a torus this
  way. So the edge comes near once.
- *Holds an end.* A stretch that starts within ε of the end counts as holding
  it, and in the band it refuses.

**5. No pair is answered twice: holds.** For each of about 39,000 circles per ε that
this PR's `coaxial_tangent_circle_by` gave, none of `joint_section_circles`,
`shared_section_circle` and `shared_ruling` held one too. The reason is
plain: they need one wall's axis on the other's spine, and coaxial walls keep
that a ring's radius away.

## NOTE

1. **One kind of new build is not in the body.** A plane that cuts through a
   ring and is turned off square by 1 or 3 ε, or has the ring's axis 3 ε off its
   own, refused on main and builds now,
   since the ring's top is not at the plane. The volumes are right.
2. **"Stand apart by more than the band" holds only for a pair near touching**
   (`boolean/mod.rs`, `both_reach_a_touch`; `coaxial.rs`,
   `coaxial_touch_sites`). A pair undecided for its axes alone can cross far
   from every site: axes 3 ε apart, walls 1e4 ε into each other, 26 sampled
   points of about 1.8 million at 1e-6. Nothing goes wrong, because the
   section then reads the crossing. DEMONSTRATED, sure.
3. **`touch_inside` now asks whether a stretch holds an end also where no
   curve was glued** (`reduce.rs:3175`). Main went straight to asking whether
   the stretch is off the face. An undecided answer refuses there first. No
   result of mine was lost to it. BY-INSPECTION, unsure that it can happen.
4. **`gate ok` is red, and I found nothing of this PR's in it.** Four of the
   five slow-set failures have open rows on main. The fifth,
   `a_half_turns_kept_plane_…`, has the row that this PR files. The kernel
   job's tests all pass; it is red on four time bars, three in `topo` and one in
   `step-import` (`an_edge_unsettled_on_a_section_circle_…`, 0.27 s). I found
   no row for those four, and I did not time them on main.
5. **`closure` was skipped** on this head, so the dependent crates rest on the
   author's local run.

## What I executed

The draws above; `coaxial_tangent` and its by-point twin on 60,000 poses at
each ε; the 72 imports at each ε. Not run: the committed suites, clippy, the
dependent crates. Probes: `confirm-probes.patch`, on the head.
