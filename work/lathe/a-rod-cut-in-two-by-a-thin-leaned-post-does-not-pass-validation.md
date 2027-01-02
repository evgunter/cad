---
id: a-rod-cut-in-two-by-a-thin-leaned-post-does-not-pass-validation
kind: issue
title: A rod cut in two by a thin leaned post comes back as a body that validation can't decide, where its round twin's passes
status: closed
opened: 2026-12-27
closed: 2026-12-28
priority: P1
cost: M
refs: [an-elliptic-cylinder-face-is-not-read-by-the-embedding-or-clearance]
branch: lathe/parting-direction
---

A rod less a post that runs along it, the post's section six times as wide as it is
thick, is two solids, one either side of the post. The cut returns them, its volume
right to the review's quadrature, and `topo::validate_pseudomanifold` refuses the
body: `CensusUndecidable`, "a curved face of one is within reach of the other". The
round twin of each pose passes.

Found by the review of parallel walls (branch `lathe/review-d`,
`review-d/probes/review_d_bodies.rs`, `tools`: `RB_SEED=7`, `RB_KIND=p`, `RB_ONLY` 6
and 29), at ε 1e-6 and 1e-9, 2 of 180 operations.

**What does not decide is not an elliptic face.** In case 6 it is a round wall of
one solid against a flat end of the other. In case 29 the rod is elliptic too, and
it is its wall on one side against its wall and an end on the other.

**A plane parts the two solids, and no face looks that way** (sampled, two million
points of the rod). The post ends inside the rod's length, on caps that lean almost
along it, so each piece is a sliver beside the post's wall at one end and nearly the
whole rod at the other, and the two pass each other like a pair of wedges. In the
plane of the post's thin way and its axis, off the thin way toward the axis:

| case | the direction that parts them best | the gap along it | the caps' normal |
|---|---|---|---|
| 6 | 2.9° | 5.6 mm | 9.6° |
| 29 | 4.1° | 69 mm | 9.6° |

Along the thin way itself the two overlap, by 0.15 m and 0.08 m. The two semi-axes of
the post's section were tried as directions of every face pair of the two solids
(`census::backstop_face_proximity`), and part none of the four pairs.

What would part them is a direction found from the two faces' own supports, and not
taken off a face: from the line between the two anchors, step to the line between the
two hulls' nearest points, a few times over (Gilbert's iteration). It only proposes; the
gap decided along it is the proof, as for every direction in
`crates/topo/src/separating.rs`. The supports there give a height and no point, so the
iteration wants the point as well. It would serve every pair of face kinds, a rod cut by
a leaning slab among them. *Not tried.*

## The poses

Each body is a disc of radius `r` about `o` in the plane of `x` and `y`, extruded
along `v` (metres). The result is the rod less the post, `topo::subtract(&rod,
&post, tol)`, at ε 1e-6 and 1e-9.

Case 6:

```text
rod   r 0.20121668361847495
      o ( 0.22803518940029793, -0.40434072922996506,  2.022854405566148)
      x ( 0.6364142385799143,   0.7670218498886816,   0.08157449801312114)
      y ( 0.7634819881163118,  -0.6113279123980602,  -0.2082629043900841)
      v (-0.3473477180159068,   0.615899809008743,   -3.0812519045839295)
post  r 1
      o ( 0.12405275643425244, -0.21996421750312248,  1.100447108779975)
      x (-0.025635755074543163,-0.7161013534062155,   0.697525382843911)
      y (-0.06416234807458396,  0.6974946655851159,   0.7137116956936205)
      v (-0.24810551286850488,  0.43992843500624496, -2.20089421755995)
```

Case 29:

```text
rod   r 0.5171945347009215
      o (-0.31128818528928265,  0.5088282297299415,  -0.08177431030148578)
      x ( 0.4288776229080339,   0.8459347181640163,   0.3169517899831464)
      y ( 0.5189419303525407,  -0.5178987001021865,   0.6800589749091209)
      v ( 0.8140777105435821,  -1.3306824347784072,   0.21385534837966744)
post  r 1
      o (-0.40703885527179107,  0.6653412173892036,  -0.10692767418983372)
      x (-0.6649072768182549,   0.33483801121119977, -0.6676689445243509)
      y ( 0.1224256438646377,   0.9306555989487658,   0.3448073634214367)
      v ( 0.8140777105435821,  -1.3306824347784072,   0.21385534837966744)
```

**The plane `d·p = c` that parts the two solids**, and so each undecided pair of
their faces. It is the best of 3601 directions in the plane of the thin way and the
axis, over the sampled points, so the gap is a little more than the true one:

| case | `d` | `c` | gap | undecided face pairs |
|---|---|---|---|---|
| 6 | (−0.99748, −0.04983, 0.05058) | 0.0576 | 5.6 mm | a round wall and an end |
| 29 | (0.69516, 0.23130, −0.68063) | −0.0268 | 69 mm | wall and wall; each solid's wall and an end of the other |

**Where the trial went in**: `census::backstop_face_proximity`
(`crates/topo/src/census.rs`), whose `faces_stand_apart(x, y, &[], band)` offers a
pair no direction but its own. The trial gathered each solid's elliptic walls' lesser
semi-axes once, before the loop over pairs, and passed those of the two solids in
place of `&[]`. The pair of solids is undecided only for its faces
(`backstop_instance_containment`). `Separation::certify`
(`crates/topo/src/separation.rs`) passes `&[]` as well, and was not tried.

## Done when

Both poses pass `validate_pseudomanifold`, as a row, and a rod cut in two by a
slender leaned post is a body that a second Boolean takes.

## Closed

Both poses pass `validate_pseudomanifold` at the three ε, their solids certify apart, and a
slab across both is taken from each (`crates/sweep/tests/a_rod_cut_in_two_by_a_leaned_post_is_two_solids.rs`).
A pair of faces that no other reading parts is read once more along a direction found from the
two faces' own supports (`separating::parted_between`), in the one reading of a face pair
(`census/face_pair.rs`), so the census, the separation doors and the operand gate all have it.

**The iteration as proposed above did not do.** Stepping to the nearest point of a segment, it
parted case 29 by the fifth step, and case 6 not after 64: the direction it had was still
8 mm short of parting a gap of 5.6. It closes in a zigzag between two slivers. The points that bear the last nearest one are kept
instead, three at most, and each step goes to the nearest point of their hull with the new
one (`crates/topo/src/nearest_points.rs`, which the clearance engine's walk shares). In a
prototype, 300 turned pairs each of a wall over a plate and of two walls, a metre across and
down to 10 nm apart, all part within 24 steps, which is what is taken. Two such walls less
than a microradian from parallel can take more.
