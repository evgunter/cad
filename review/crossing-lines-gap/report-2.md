# Second reading of `oneround/crossing-lines-gap` (PR 11767)

Head `b7d5a618e7675ca689a7faf6d3b2e89f07127bc1`. The base is PR 11880's head, `28263d57a4a`, and "base" below means that commit and not `origin/main`. The change is `28263d57a4a..b7d5a618e76`. I read PR 11880 only where this change rests on it.

## VERDICT: APPROVE-WITH-FIXES

MAJOR 1 and MAJOR 2 of the first report are closed. No answer that I drew is wrong, and no whole answer beside a wedge or in a Boolean differs from the base's. What has to be fixed is a claim. The wait "from within ε" (`RayPass::within`) is said to be needed, and two rows are said to go red without it. On this head both stay green without it, and so does every other row I ran.

**0 MAJOR, 2 MINOR, 5 NOTE, 11 style.** Before it lands, the branch also has to be merged with main, and CI has to run (NOTE 1).

## 1. The first report's findings

| Finding | Now | By what |
|---|---|---|
| MAJOR 1, a thin wedge read `In`, a block lost | **Closed** | Executed, below |
| MAJOR 2, the end that waits is ordered by its rounded place | **Closed**, and by PR 11880's order, not by `within` | Executed, and MINOR 1 |
| MINOR 1, points at 10.05 ε to 10.6 ε lose their answer | **Stands, now disclosed** in the body | Executed, section 3 |
| MINOR 2, three readings held by no row, or one distant one | **Closed for two**: `a_pass_over_a_box_is_read_from_the_nearest_ends` is red with the gap, an end's distance, or the place read from one end. The start's reading is still held by the one `side_reader` row alone, which is enough | Executed |
| MINOR 3, `UnitVec3::cross` unheld in geom-core | **Closed**: with the plain cross at `f64`, `a_cross_of_two_directions_keeps_its_digits_near_one_line` is red, 1 of 243 | Executed |
| MINOR 4, the skew walls' touch point | **Stands, filed** as a row. `Skew` is no longer in this change | Read |
| MINOR 5, the slow set names a dead row | **Closed**: the entry names the new row, and the function exists | Read |
| NOTE 1, `work/inside/log.md` overstated | **Closed** | Read |
| NOTE 5, the deleted box row's property | **Closed**: ported as `a_ray_from_beside_an_edge_answers_over_a_box_what_its_members_do`, with my three places. Its seed is fixed, so its two floors are safe | Read, and green at the three ε |
| NOTES 2, 3, 4, 6, 7, 8, 9 | Nothing to do then or now | - |

None of them is argued down.

### MAJOR 1, by my own draws

These are points beside a thin wedge's edge, near its ends, with vertices at the origin and out to 300 m and 800 m. Two of the five draws reuse the first report's seeds, and three are new. "Wrong" is a whole answer over all 16 rays.

| ε | points | head wrong | head differs from base | the old order planted in the head, same draws less the through-the-edge ones |
|---|---|---|---|---|
| least | 60,000 | 0 | 0 | **2,193 of 36,000 wrong** |
| 1e-9 | 60,000 | 0 | 0 | **64 of 36,000 wrong** |
| 1e-6 | 60,000 | 0 | 0 | 0 of 36,000 |

No single first ray is wrong either.

**Booleans** of the wedge and a block beside it, 3,000 at each of the three ε and each of the origin and 300 m, 18,000 in all: the head's solid counts are the base's in every group. With the old order planted, `block - wedge` comes out with 0 solids in 172 of the 6,000 at the least ε and in 2 of the 6,000 at 1e-9. About one in ten of the clear draws and one in four of the draws by an end are refused, on both trees.

**The row goes red.** With the old order planted, 9 rows are red at the least ε. Both wedge rows are among them (`a_ray_past_a_thin_wedges_edge_...` and this change's `a_ray_by_the_end_of_a_thin_wedges_edge_...`), and so are the Boolean row and `a_box_is_not_read_past_a_corner_that_stops_a_member`.

### MAJOR 2, by my own draws

Rays aimed through an edge's line, and by its ends, on my prisms: 70,167 clear points at the three ε and three distances, and 139,296 more from 160,000 drawn at the least ε and 1e-9. No whole answer is wrong, and no first ray is. Over the 70,167, no whole answer differs from the base's.

**No row goes red with the wait put back at the bare place**: MINOR 1.

## 2. New findings

### MINOR 1. `RayPass::within` no longer does what it says, and the two rows that name it do not go red. DEMONSTRATED

`crates/topo/src/census.rs:19842`, `crates/topo/src/solid_contain.rs:3721` (`Waiting`) and `:4089`, `solid_contain/waiting_rows/on_demand_against_first_rows.rs:439` and `:497`.

The PR body says of `a_ray_along_an_edge_counts_no_face_before_the_end_it_is_in_band_of` and `six_rays_along_an_edge_that_a_bare_place_misread_read_no_side_inside`: "each red with the end put back at the bare place". That was true before PR 11880 was merged in. I made `within` return `self.along` and ran them:

| planted in the head | the two rows | the other rows |
|---|---|---|
| bare place, at the least ε, 1e-9 and 1e-6, three runs each | **green** | not run in these |
| bare place, at the least ε and 1e-9 | green | 142 of 142 green. At the least ε the 42 curved-edge and near rows too |
| bare place **and** no faces at a waiting end, at the least ε and 1e-9 | green | 142 of 142 green |
| bare place **and** the old order, at the least ε | **both red**, 159 rays wrong | 9 more red, those of the old order |

In the 139,296 points above, the head and the bare place answer the same number of rays and points, and none wrongly. So what cures MAJOR 2 now is the order.

There is a reason, by reading. An end matters only where the gap is at most Kε. At the bare place the ray is the gap away from the edge's line, and both of the edge's faces hold that line. So the ray stands at most Kε off either face there, and "face before end", which asks for more than Kε, is never shown. The face and the end are summed, and the ray is set aside. This holds for the edge's own two faces. It does not by itself cover a third face, where I have only the draws.

**What follows:**

- The doc of `within`, the doc of `Waiting`, the two rows' "Red where" and the body all give a reason that is no longer the reason. The body's "Waiting at the bare place read 979 of 24,000 rays on the wrong side" is from before PR 11880, and does not say so.
- `no-row-turns-on-which-of-a-met-edges-two-faces-orders-it` says that no row turns on a waiting end's faces "since an end waits from where the ray comes within the band's zero". That is not the cause: without that wait they turn no row either.
- The code is safe as it stands. An earlier wait can only refuse, and in my draws it cost no answer.

Either the wait goes back to the bare place, with the argument above, or its docs say what it is kept for and the row that asks about the faces asks about it too. Confidence: sure of the plants, likely of the argument.

### MINOR 2. The loss of single rays by an edge's end is in the body by the old counts only. DEMONSTRATED

The body gives both counts as "from before PR 11880 was merged in". It is a fair disclosure, and the counts can now be given on this head (section 3). The direction holds at each ε. The sentence after them, that PR 11880's order "only sets more rays aside", is right of the order, but it leaves the reader to guess by how much. Confidence: sure.

### NOTES

1. **No gate has run on this head.** GitHub reports the PR as not mergeable with main, and the one check at `b7d5a618e76` is the failed `merge ref`. A trial merge with `origin/main` at `e0adbc45957` conflicts in `crates/geom-brep/src/lib.rs` and `crates/topo/src/solid_contain.rs`. Main has changed the second by 23 added lines and 8 removed since the merge base, so the merge there is small. What is approved here is still not quite what will land.
2. **The waiting end's faces are kept with no row, and the row for that question is honest.** I dropped the first, the second, both, their effect on the place alone, and their runs alone: 142 of 142 green each time, at the least ε. The argument under MINOR 1 would cover most of it. What it leaves out is a face whose crossing the box does not offer, while a member's met edge stands for it. That is the pose to look for.
3. **The rows that went are replaced, or had nothing left to hold.** `segment_fuzz`'s two closed-form rows and the rows of `Reach::of_line` and `decide_past_between` tested functions that are gone, and no caller is left. `ray_pass` in `two_lines_pass_is_read_within_the_floor_at_any_angle` takes over the accuracy, and is red for the plain cross, for `ahead` as an advance, and for both wrong signs of an end. `a_waiting_ends_gap_known_at_one_end_...` held a case that one reading cannot make. Of the corner row's poses, one is left.
4. **Nothing that PR 11880 added now stands twice**, except what MINOR 1 says: its order and `within` guard the same thing. The two wedge rows share one tally and differ in their draw, and both are wanted.
5. **Boxes**: of 2,000 at each ε, 1,543 build (the rest are refused by my own prism builder, on both trees). The same number answer as on the base, and none is wrong against its members. 1,449 more boxes about single edges show no box that disagrees with a member.

## 3. What is lost

**Points.** 40,000 points about prisms' edges and corners at each of three ε and two distances, 240,000 in all:

| | base | head |
|---|---|---|
| whole answers lost on the head | - | 8 |
| whole answers won on the head | - | 0 |
| points past 10.05 ε refused, all six runs | 1,253 | 1,261 |
| farthest refused point | 14.1 ε | 14.1 ε |

So the count holds: about 1 in 30,000, on the same kind of point. The 8 are 3 points, each at two or three ε, at 10.07 ε, 10.18 ε and 10.59 ε from the boundary. Between 10.05 ε and 10.65 ε the base refuses about 24 in 100 already. **Nobody would ask about such a point for its own sake**: it is 1e-8 m off a face at ε 1e-9. It could come from a caller's own sample point, and there the door refuses and does not answer wrongly.

**Rays by an edge's end**, clear points of my draws, the first ray:

| ε | answered on both | answered here only | answered on the base only | whole answers that differ |
|---|---|---|---|---|
| least | 1,690 | 1,570 | 323 | 0 |
| 1e-9 | 3,025 | 525 | 758 | 0 |
| 1e-6 | 3,465 | 6 | 828 | 0 |

My draw is not the author's, so the shares differ, and the direction is the same: more set aside at 1e-9 and 1e-6, fewer at the least ε. The door's mean number of rays, over the points near a boundary, goes from 1.246 to 1.167 at the least ε, from 1.165 to 1.174 at 1e-9, and from 1.191 to 1.213 at 1e-6 (vertices near the origin).

## Style

I exercised Q1, Q2, Q3, Q4, Q5 and Q7. The ones that matter most are marked **[most]**.

1. **[most]** `census.rs:19842`, `solid_contain.rs:3721`. Q2 and Q4, sure. The two docs argue at length for a wait that a merge made idle. They were true when written. The class is a reason that an upstream merge retires, and I would look at each doc in this change that says what "can come out on either side".
2. **[most]** `on_demand_against_first_rows.rs:439`, `:497`. Q3, sure. "Red where the end waits at the place itself" is false for both rows. The six pinned rays now pin PR 11880's order, and their name says otherwise.
3. **[most]** `on_demand_against_first_rows.rs:428`, `least_band`. Q1, sure. It writes 1.37e-12 and 1.37e-11 by hand, while `test_utils::least_eps()` reads the number from `.config/least-eps`. `profile/src/seg.rs:5647` and `profile/src/validate.rs:3842` have functions of the same name, and `census/elliptic_gap_fuzz.rs:676` has the same literal pair.
4. `solid_contain.rs:4103`, `span: (along, along)`. Q7, likely. Stands from the first report: a line edge's span repeats its place.
5. `solid_contain.rs:5229`, `near_passage`. Q1, unsure. With a span of no width, it asks nearly what `near_edge` asks one line above. Taking it out turned none of my 142 rows red, though the curved-edge rows were not among them. It is older than this change.
6. `edge_gap.rs:177`. Q2, likely. "No proof is given that a box ... reads as the members" stays, and the sentence that named the rows which looked for a counterexample went. It now admits a gap with no pointer to a row or a tracker file.
7. `solid_contain.rs:4064` (`off_start`) and the vertices' `behind`. Q1 and Q7, sure. "Behind the start" still has two rulers, one across and one along. It is documented now, and it is where the lost points come from.
8. `on_demand_against_first_rows.rs:435` and `census.rs:19857`. Q8, sure. One line runs past the wrap ("The crossings of the edge's faces"), and one stops short ("a wide one. The"). `solid_contain.rs:194` to `:199` is rewrapped in part, and has both.
9. `near_parallel_rows.rs:354`, `a_ray_that_starts_on_an_edge_reads_no_side`. Q3, likely. It used to ask for `Unsettled` at the finer ε. It now takes any error, so it holds less than the name of the old one did.
10. `side_reader_boxed_brick_rows.rs:362`. Q5, unsure. "(and not off its stored line, as `census::line_passes` does)" describes the tree that a row was once red against, by contrast with the current one. It can be read either way round.
11. `work/oneround/a-quotient-by-a-decided-sine-...md`. Q5, likely. The closing note's "no quotient, and no charge" is true of what is decided. The place is still a quotient, as the note's next line says.

Of the first report's style findings, 3, 7, 10, 11 (at the line it named), 12 and 15 (in substance) are answered, and 6 in part. 1, 2, 4, 5, 8, 9 and 13 stand, and none of them is large.

## What was executed, and what was only read

- **Executed, release, both trees**: 180,000 wedge points, 18,000 Booleans, 81,000 drawn points about edges, 240,000 points near a boundary, 6,000 boxes and 1,800 more about single edges. On the head alone: 80,000 more rays along edges, and the same again with the bare place.
- **Executed, debug, head**: 142 rows of `solid_contain`, `side_reader`, the near-parallel rows, the census's pass rows and the families, green at the three ε. 19 plants over them at the least ε, of which the bare place alone, and with no faces, were run at 1e-9 too. The old order also over the 56 spline, segment and curved rows that the other runs leave out. geom-core's 243 `linalg` rows, with one plant.
- **How the rows were built**: to fit the memory of the machine, I took `#[test]` off about 6,100 rows of `topo` in files that do not read a ray. So "no row goes red" means none of the rows named here, and not none in the crate.
- **Read only**: the tracker rows, the audit table, the logs, the slow set, the gate script, and the style section.
- **Not run**: the crate's whole fast set, sweep's rows, clippy, the gates. CI has run none of them on this head either (NOTE 1).
- **Draws that count for nothing**: one triangle of mine is wound the wrong way, so its body is inside out (case 33021, read the same on both trees), and I left it out of "wrong". A draw of two ribs over a box failed to build on both trees, so I say nothing of that shape.
- **Limits**: my bodies are prisms with straight edges. I drew no sharp edge between curved faces.
