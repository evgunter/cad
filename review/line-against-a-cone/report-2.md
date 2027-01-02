# A line against a cone: the second read, of the fix pass and of the cure after it

Heads: **H** is `0cc38ed46ac`, the fix pass, range `71018560ec1..0cc38ed46ac`. **C** is `6005ccc1436`, which adds the
merge `d35ae7fb30b` and the cure of the pairing. **P** is `71018560ec1`, the head of the first read. Each figure says
which head it is from. PR 12440's body was read; it had no comments.

**VERDICT, the whole unit at C: APPROVE-WITH-FIXES** (one MINOR, m6). **At H alone: NOT-MERGEABLE-AS-IS**, by the wrong
answer that the author found (M2), which C cures.

## A correction to the first report

The first report says "no reader takes an order from the two". **That was wrong.** `RootCross::ordinal` in
`solid_contain.rs` does: two faces of one cone were paired by a root's place in each face's own list. I followed the
edge's readers and looked at the ray's for its count, and not at how one face's list is matched with another's.

What would have turned it up, for the next brief: **"For each list this change can now shorten, reorder or leave
something out of: who indexes it, and who pairs it with another reader's list of the same thing?"** And, for draws: **two
faces of one carrier, of very different sizes, with the ray in the band of an edge of one.** My first bodies had one face
to a cone.

## Findings

**M2. MAJOR at H, cured at C. DEMONSTRATED. A point outside a grooved cone reads `In`.** `solid_contain.rs`,
`ray_crossings`, `key`. Found by the author; reproduced here on other bodies. A cone 1.5 m high, tip down, a groove at
0.1 m, its slope k: 22 of 1,188 points 4 mm to either side of the wall are wrong at H (8 at k = 1, 14 at k = 1.5),
none at C, at 1e-9. Drawn at random over cones with one to three grooves: 6 of 59,971 points wrong at H, 0 at C on
the same draws. sure

**m6. MINOR, new in the fix pass, in H and C. DEMONSTRATED. Over a box, `line_cone_roots` can answer `Two` with a
root that is poison.** `line_quadric.rs`, `cone_roots`. The depth rung decides two roots on the discriminant formed by
the vertex. `cone_roots` then meets the two that it forms itself, by the apex and by the root, and not the decided one.
Their boxes can reach zero where the decided one does not, a divisor then holds zero, and the meet of a good reading
with a refused one is refused. P answered these boxes.

| H against P, 40,000 boxes | H | H with the decided discriminant met too |
|---|---|---|
| Rays P answered and H does not (three of the four sets) | 5 | 0 |
| Edges P answered and H refuses (the same) | 125 | 11 |

In the cases I read, main refuses too, and H answers about 1,560 that P did not. It is loud as
far as I can read: an edge refuses, and a poison root decides nothing in a ray. So it is a lost answer and not a wrong
one. Passing the decided discriminant into `cone_roots` cured it in a trial, and cost no answer. The row
`a_box_of_two_roots_answers_neither_with_poison` is on this branch: red at H and at C, green with that trial. sure

**n3. NOTE. Two things that no row holds.**
- The last meet of the two readings of a root can be dropped, and none of the six rows I ran for the fix goes red.
- `cone_door`'s miss: a planted defect that skips at half the ball's radius gives 2,281 wrong answers in 140,400 rays
  in my draw. I know of one row that reaches the branch, sweep's `a_point_far_from_a_cone_is_outside_it`, and that one is
  answered rightly by a skip that is too eager. I could not finish topo's `solid_contain` rows on that defect in 250 s,
  so whether one of them catches it is not known. likely

**n4. NOTE. `cone_way` answers `Out` where the slope's box has no middle.** `line_quadric.rs`. BY INSPECTION. It cannot
happen after `one_way` has shown the slope's sign on the same form, and no draw met it. But it is a silent answer in the
one place whose mistake is silent, and the arm says nothing of why it cannot be reached. likely

**n5. NOTE. The body.** "Main merged once (e0adbc45957)": the range holds two merges, `c5bd88dee5d` and `f4fbcebbe88`, and
`e0adbc45957` is main's own commit. "No member's root fell out of its box" is right for an edge, which refuses; a ray's
answer has the poison root of m6. sure

## What was asked

1. **M1's cure: stands (executed, H).** My own draw beside the apex, 6,000 lines at each ε and two seeds:

   | Off the wall by over ε | 1e-6 | 1e-9 | 1e-11 | 1.37e-12 |
   |---|---|---|---|---|
   | P | 0, 0 | 0, 0 | 94, 92 | 371, 402 |
   | H | 0, 0 | 0, 0 | 0, 0 | 0, 0 |
   | H, the worst, in ε | 4.9e-7 | 3.9e-4 | 0.060 | 0.32 |

   48,000 more in eight families made against the argument: half-angles from 3e-10 to 1e-3, and to 1e-9 off flat; the
   run's end as its nearest point; a root within 30 ε of the run's end; both roots near the apex; a line through it or a
   hair off; a run that starts far off. None off by ε, missed or invented. The worst is 0.46 ε, and no root is over 0.9 of
   an ulp of the line's own numbers. So below 1e-8 rad nothing was seen to break either. The single root, which is read
   once only, held in the same draws. 28,000 lines of the first read's families: no wrong reading.
2. **`cone_door`'s miss: stands (executed, H).** 46,800 rays at each of three ε on caps and bands, past the ball, at twice
   its radius and at its radius to within 0.3 to 30 ε, starting inside and up to 1,000 km off: no wrong answer, 5,961 set
   aside by the ball at 1e-9. With the skip taken out the answers are the same, but for one more refusal at 1e-6. The ball is about the apex and reaches the
   edges' covers, and a cone face is farthest from the apex on its boundary, so it holds the face (read only); it read the
   slant to an ulp. A wrong miss needs the distance wrong by a whole radius. Over a box: 6,277 of 12,000 set aside at
   1e-9, and no member of one of them, at nine places, meets the face.
3. **m3: cured (executed, H).** Of 53,000 boxes against main, its answers lost are few (at most 7 in a set of 6,000, where
   the first read had 124 of 496), and no member's root was outside a box's finite root. What is left is m6.
4. **The rest (H).**
   - m1: both geom-brep rows green at 1e-6, 1e-9 and 1.37e-12. The rim row in sweep: read only.
   - m2: each new row goes red for its defect, at all three ε: no second reading reds the narrow cone and the box;
     forming by the vertex reds the root beside the apex; a place as wide as its box reds the box; the depth over `|A|`
     alone reds the chord.
   - m4 filed as a tracker row that says what the two readers do; m5 and n1 stated in the body. All as asked.
   - Style points: taken, the three that mattered among them.
5. **Who else reads the list as the whole carrier's (C, read only).** In `solid_contain.rs`: `key`, and through it `claims`
   and the sharing of a root. `curved_edges::read` takes the nearest of a face's own list for that face's own edge, and the
   root left out stands farther off than the run is long. An edge's readers take `cross`'s meetings, which are ascending
   and on the span; `offset_derive.rs` takes the first and last of those, on its own span. A wall's, sphere's and torus's
   lists are whole on every face. A spline's leaves out windows that one face's ball clears, but where both faces
   answer, both leave out the same. I found no other.
6. **The merge (C).** The other root is off the run, over a box too: `one_way` shows it farther past the run than the run
   is long, for every member. Of 2,147 boxes read `One`, with 10,001 members so read, none had a member with two roots on the run.
   A root a few ε past the run's end, at the rim where the ball is tight, misplaces the order by no more than that.
7. **The cure (C): stands (executed).** A double cone is a quadric, so a line goes into it once and out of it once: two
   faces on two nappes cannot be crossed the same way at two places. 30,000 lines each read over two runs: of 794 where
   the short run gives one root and the long one two, all are paired rightly, and 355 of them are the second of the long
   list, which H pairs wrongly. The way agrees for every member of those 2,147 boxes. 189,894 points of turned, grooved
   cones at three ε: none wrong, one refused.

## Style

Questions Q1 to Q8 asked. **(!)** marks what matters most.

- **(!)** `solid_contain.rs`, `RootCross::ordinal`: a place in a list for five carriers and `ConeWay as usize` for the
  sixth, with the apex's double root given the number of a way in. The bug was that a number's meaning was left to the
  reader, and it still is. Q1, Q8. sure
- **(!)** `line_quadric.rs`, `cone_roots`: "met ... of the discriminant, which is one number wherever the quadratic is
  formed" reads as if every reading of it were in the meet. The one that decided is not (m6). Q5. sure
- `solid_contain.rs`, `root_off_the_face`: the doc is about a root `p`, and its stated reason is that one not shown off is
  asked of its trim. `cone_door` now asks it of a point that is no root, and goes on to the cone and not to a trim. Q4, Q5. sure
- `line_quadric.rs`, `cone_way`: the quadratic that the pose has just formed is formed again, to read a sign that
  `one_way` had. Q7. likely

## Rubric

Idiom and structure 4. Test quality 4: each row of the fix pass is red for its defect. Doc and comment honesty 4.

## Executed, and not

Executed: the counts above, by an oracle of exact rationals and 70 digits for lines and by the meridian's polygon for
points. Also at H, 86,000 points on grooved cones in general position and 120,000 by a groove's rim with the body not
turned for it: no wrong answer, so the bug needs the steep ray to be found at all. geom-brep's rows of this file's two
modules at C, 1e-9 and 1.37e-12: 23 green, and m6's.

`rays_beside_the_ball.rs` is a fragment for `cone_ray_rows` in `solid_contain.rs`; `grooved_cones.rs` is a program on
`topo`, `sweep` and `geom-core`, run as `<seed> <bodies> <points>`.

Not run: any row of sweep, the author's new one among them; topo's `solid_contain` rows; the full suites; the 216 bodies
and the boss tables; bodies over a box; a comparison of the grooved cones with main; clippy and the gates.

With more time: grooved bodies over boxes; the same pairing for a wall, sphere and torus cut into very unequal faces;
and a row that holds `cone_door`'s miss from its eager side.
