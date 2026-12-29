# PR 12306, full review at `39bb386430e`

**CHANGES REQUESTED, for finding 1 alone, which is two words.** The cure itself
holds: nothing is lost, and nothing it builds is wrong.

One build on main at `a299242cae`, with PR 12287 in it. "Before" is that build
with the first meridian alone on the path with no crossings and main's nine on the
other (`switch.patch`).

## Findings

1. **MAJOR, demonstrated on the hosted run (sure). The lint job is red, by this
   PR.** `rustdoc` finds no `interior_cuts::meridian_turns` from
   `boolean/ops.rs:8905` and `:9618`: the function is private to its module. Drop
   the link brackets, or make the function `pub(super)`.
2. **MINOR, demonstrated (sure). It does not compile beside PR 12287**, which has
   landed: `name_the_inputs_edges` needs `restood: _`. With that line both hold.
3. **MINOR, demonstrated (sure). "The order does not matter" is not so in every
   scene.** The circle's vertex moves to the *other end of the cut* where the two
   operands change places:
   - ball less a ring-shaped hole, a three-sided and a round one, met with a block:
     (−0.9329, −0.2904, −0.2130) in one order, (−0.2878, −0.9565, −0.0468) in the
     other;
   - ball less a ring-shaped hole and a slot, joined with the block:
     (−0.2214, −0.4587, −0.8605) and (−0.1188, −0.7341, 0.6685).

   Both refused before, both have a ring-shaped hole (a post left standing in the
   hole), and the meridian is one in both orders. The names are the same, as are
   volume and faces, so no selection moves. The row
   `a_flats_circle_keeps_its_vertex_in_either_order` has one square hole and cannot
   see it. Also, one cut's tools listed flat first keep the first meridian's
   vertex, and listed hole first the turned one's. Correct the body, and
   file it (P2) or let it stand.

4. **NOTE, demonstrated, main's own.** Ball of radius 1, holes cone, round and round
   that run into one another, and a flat (seed 16). As one cut, the tools listed in
   one order leave 10 faces and one tied name, and in the reverse order 8 faces and
   none. The volume is the same (3.7433274). It is the same before this PR.

## What held

| asked | result |
|---|---|
| nothing that builds is lost | holds: 402 answers over 27 scenes; 258 build both ways, with the same names at the same places |
| what newly builds | 132, all with the volume of the same solid made another way |
| other words | 12 refuse before and here, in one scene of three holes, for a tied name of an edge (`MemberEdgeTied`) |
| meshes | 390 of 390 close |
| names by order | the same but for the vertex in 3, and one scene that is main's (4) |
| ε 1e-6 | 205 answers: 204 as at 1e-9. One refuses, in the order with the flat first, and does so before too |
| ε 2e-12 | 58 answers, all as at 1e-9 |

**The scenes** are where the author's are not: poles in any direction; one to three
holes of round, cone, slot, three-sided, square and ring-shaped section, slanted and
off the middle; holes that share the flat's meridian; blind and through; flats 0.45
to 0.9 out; and a second flat beside the first, facing it, or anywhere. Each solid
is made as a cut, the flat first, one cut in every order, a meet, a join, and the
flat less the ball. Volumes were compared among these to 1e-6 and with a count of
points.

**By reading.** Each try starts from the body as it was, and an arc split by a try
that fails is thrown away with it. A reading in band ahead of the answer refuses. A
kernel fault in a later try stops the search and is raised, where before the refusal
stood: I met none.

## Not run

The author's own rows (hosted ran them green), interval scalars, saving and loading.
A hole just beside the poles, which the author files. The runs were stopped at 27 of
400 scenes, since each answer takes some seconds.

## Style

- **Q8 (unsure).** `whole = body.clone()` runs for every cut, also where the first
  meridian takes it, as on main. For a large body with many flats that is a copy a
  cut. It could wait for the first failure, if a failed try told whether it had
  split an arc.
- **Q3 (sure).** The row in finding 3 cannot see the case in finding 3.
- Q1, Q2, Q4, Q5, Q6, Q7: nothing to add. The body is open about what still refuses.

Probe: `review_12306.rs` (`rb_fuzz`), registered as a test of `editor-core` with
`switch.patch` applied; `RV_ONE=1` is "before".
