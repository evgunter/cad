# Review of PR 11671, frozen head b13370980e9

**Verdict: NOT-MERGEABLE-AS-IS at the frozen head.** There are two MAJORs. The later commit cef15575cb5 cures the first; I read it and re-ran the hunt on it. With that commit the verdict is **APPROVE-WITH-FIXES**, and what must still change is the sentence in MAJOR 2.

The repair itself holds. `edge_on_tangent_line` closed wrong in 0 of my 1,216 boxes. `own_meeting`'s remainder is sound outside the way out at a point.

Lengths below are in ε. "Closed" means nothing was left undecided.

## MAJOR

**M1. The way out at a point is wrong over a box** (claim 4). DEMONSTRATED, sure. `curve_pair/walk.rs:846-852` at the frozen head.
- **Pose:** a line turns about its own fixed origin, 0.9ε beside a fixed line, at sine 0.003. `own_meeting` answers [0, 0] and reads nothing. The members' own crossings, five of five closed, run over ±82.6ε.
- **Drawn hunt**, 12,000 draws at each ε, pairs in band at every member:

| ε | right | wrong | worst |
|---|---|---|---|
| 1e-9 | 8,364 | 12 | 2,206ε |
| 1e-6 | 5,023 | 15 | 737ε |

Every wrong one is a line turning about a fixed point.
- **Through `meet`:** it can hand over such a pair. For a line tilting out of its plane over a straight spline, the place found is point-valued. The way out gave [0, 0] where the closest pairs run over ±4.5ε.
- **Through `edge_on_tangent_line`:** not reached. I did not find an edge on a wall and a ruling that both stand at points while turning. By reading, unsure.
- **cef15575cb5** asks `T::WITNESS` instead. The same draws then give 0 wrong of 8,376 and 0 wrong of 5,038. `Dual`, `Sym` and `Probe` delegate that constant, so they follow their base. Its new row is good, and it also kills a mutant that survived before (m1).

**M2. "At every member of a box, one of the first curve" is false** (claim 1). DEMONSTRATED, sure. The `Meeting::point` doc, `curve_pair.rs:242-245`. cef15575cb5 does not touch it.
- **A meeting at the second curve's end:** the point is that end itself (`pose.rs:1641`). It is off the first curve by more than 1e-3ε in 123 of 155 closed boxes at 1e-9 and 135 of 267 at 1e-6, by up to 0.98ε.
- **Closed touches:** 10 of 62 and 38 of 387 are off the first curve, by up to 0.45ε. In these the conics' reading places the point on the second curve (`pose.rs:3520`).
- **What does hold, in every draw:** the point is within ε of both curves, and every place of the first curve between it and the member's own crossing is within ε of the second. That is 3,516 and 1,502 closed crossings, worst 0.989ε. All closed crossings (2,438 and 981) are on the first curve.
- I know of no wrong answer from it. It is MAJOR by the brief's rule, since readers are told to lean on the sentence.

## MINOR

**m1. The drawn row cannot see the step's sign.** DEMONSTRATED, sure. `own_meeting_rows.rs`, `a_box_holds_every_members_own_crossing`. With `s - ds` for `s + ds`, all four rows pass at the frozen head. The same mutant is wrong in 795 of 2,100 answered draws of my hunt. The row's boxes are all symmetric about the pair they are read at. cef15575cb5's new row kills this mutant.

**m2. "Bit for bit" at `f64` is false** (claim 6). DEMONSTRATED, sure. `own_meeting` returns the first curve at `s`, not `Meeting::point`.
- It differs for every meeting at the second curve's end (up to 0.996ε at 1e-9), and by up to 0.45ε for Circle×Ellipse.
- For what `edge_on_tangent_line` asks at 1e-9, an arc against a line, it differs in 189 of 628 circle pairs and 173 of 644 ellipse pairs, by at most 1e-5ε. So no answer should move there beyond a margin's last digits.
- Nothing new is asked or logged at `f64`.

**m3. `touch_on_glued_locus` is safe by the log, not by its answer** (claim 7). DEMONSTRATED, sure.
- **Asked alone**, it closed wrong in 32 of 96 closed boxes.
- **Through the arm that asks the boundary first**, no box of 152 closed. In 40 of them the arm still gave an answer that some member contradicts.
- **Why:** `reduce.rs:5930` turns every unread or refused boundary reading into `Interior::Unseen` and goes on. All that marks the box is the escalation that the boundary pass logged.
- So the new sentence at `reduce.rs:4229`, that no member's meeting stands past a boundary the edge is decided clear of, describes something this arm does not check. My drive never closed a box, even with the end 20 slides off, so it neither confirms nor refutes the body's 65 of 65.

**m4. A bare silent skip.** By inspection, sure. `census/point.rs:1274` returns early where ε is not 1e-9. The implementer discipline (§8) wants `vacuity::stood_down`.

**m5. A varying-seed search carries an anti-vacuity floor.** By inspection, sure. `own_meeting_rows.rs`, `gave > 0 && slid > 0`; the same section says not to mix the two.

## NOTE

- **n1. A member's `f64` place can lie outside the box's enclosure.** DEMONSTRATED, sure. For a line tilted one way over a spline, the box gives [-9.0, -7.2]ε, right for the closest pairs, while each member finds and hands back 0. Those members are not closed. Where the reach would pass about 10ε, `meet` refused. So a member can read in band where the box decided; I found no opposite answer.
- **n2. The readers' rule** (claim 2) is sound for the side. A thing decided 10ε clear of the second curve can be only 9ε from the member's own place, so that member may read in band. By inspection, likely.
- **n3. The remainder** (claim 3) holds. In 300,000 exact arc pairs the step's true error was at most 0.573 of `√2·K·off²/g`, and `off` was never shorter than the true distance. It rests on K bounding |C''|/|C'|², since the step is taken in the parameter. The code's bounds do that; the doc says only "summed curvature". Likely.
- **n4. A reader missing from the body's table:** `ContactPlaces::of` (`census.rs`, about 19750). It hands crossing points to `faces_bounded_at`, which asks another body's faces about them (`at_rest.rs:2378`). Its one caller is at `f64`, so no box reaches it today. By inspection, sure.
- **n5. Cost** (claim 8). Not measured on documents. In my drive every box with the face's end within 6 slides stayed open, which matches the body. A touch now gives no place over any box, so a smaller box does not settle one. By inspection, unsure.
- **n6. Three mutants survive the rows:** the √2 dropped, `curvature(off)` for `curvature(span)`, and a reach of 1 for 4. The first made no new wrong answer in 3,000 hunt draws; the other two I did not hunt. Dropping the division by the sine is caught.

## Boxes against members (claims 5 and 7)

| drive | right | wrong | open | no answer |
|---|---|---|---|---|
| `own_meeting`, 1e-9, with cef15575cb5 | 8,376 | 0 | 511 | 2,073 |
| `own_meeting`, 1e-6, with cef15575cb5 | 5,038 | 0 | 201 | 4,923 |
| `edge_on_tangent_line`, a wall inside (radii 2, 1.05) or beside (2, 0.5) another, inner radii 1 and 0.25 | 200 | 0 | 788 | 228 |
| `shared_interior_witness`, a slanted corner crossing an edge | 89 | 0 | 106 | 0 |

- "No answer" for `edge_on_tangent_line` means it returned `None`.
- The enclosure over the true slide, at 1e-9: median 1.26, 90% under 4.9, 99% under 27. Two lines in space are the worst, 100 at the 99th percentile (488 at 1e-6).
- The draws covered lines, circles, ellipses and cubic splines, coplanar and in space, both orders, sines 1 to 1e-4, with spans ending near the pair and arcs near parameter 0.
- The witness drive went through `meeting_witness` on straight edges only. `materials_meet` was read, not driven.

## Style

Exercised: Q1, Q2, Q5, Q7. No fixes proposed.

- **Q1/Q2, `curve_pair.rs:242-259`, sure.** The promise and the rule are prose on a public field that every reader takes directly. Nothing in the type says which curve the point is on, and M2 is that gap. A type or a private field with two readers would have had to answer it.
- **Q2, `own_meeting`, sure.** Its precondition (a pair in band at every member, inside both spans) is prose only, and it takes a bare `(T, T)` where the caller held a `Meeting`.
- **Q7, `census/point.rs:688`, sure.** The caller projects the point onto the line to rebuild the second parameter, which `meet` had and `LocusMeetings` drops.
- **Q5, `census/point.rs:688-710`, likely.** The closure has three ways out: a place, an "unread" that it files itself, and an "undecided". A reader must follow `unread` to learn that both failures end as `Pushed`.
- **Q5, `a_step_not_shown_to_close_gives_no_place`, sure.** The doc says ±1e-7 and ±3e-6 of slide; the code writes 1e-10 and 3e-9 of height. They agree only after dividing by the sine.

## Run, and only read

**Run:** the geom-brep hunt before and after cef15575cb5; the `own_meeting_rows` with five mutants, before and after; the topo probes and the author's topo row on code with cef15575cb5. The topo probes also ran at the frozen head, on a shorter grid.

**Not run:**
- `edge_on_tangent_line` against a plane: my harness's turn is not admitted as a rigid motion over a box.
- Any whole document or whole suite, `Sym<Interval>`, and mutants of the topo row.
- `edge_on_tangent_line` at 1e-6.

**Only read:** the writers' table, `divide`, `loop_crossing`, `rest_place`, `rim_wedge`, `cuts_of`.

There were no comments or reviews on the PR when I last looked, and no commit after cef15575cb5.

Probes are pushed to `review/own-meeting` (d6e7e8ef5b7, on top of cef15575cb5): `crates/geom-brep/examples/rv_own_meeting.rs` and `rv_point_way_out.rs`, `crates/topo/src/census/rv_meeting_rows.rs`, `crates/topo/src/boolean/rv_locus_rows.rs`. After the last run I took the plane poses out of `rv_meeting_rows.rs`, and I have not rebuilt that file since. The mutants are not in the branch.
