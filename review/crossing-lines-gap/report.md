# Review of `oneround/crossing-lines-gap` (PR 11767)

Two heads, against `origin/main` at the merge base `ac545d3f15`. **[f352]** is the frozen head `f352de6e31`, where most of this was measured. **[aa0a]** is `aa0a3b0d21`, which mends the end that waits, poses the cross as `Real::cross_of_units` and deletes the coplanar twin. I re-measured the ray, the boxes at 1e-9, the symbolic scalar and C9 there. What carries no mark is from [f352]. One full review. All probes are my own, with their own exact oracles (rational or 400-bit arithmetic on the stored numbers).

## VERDICT: NOT-MERGEABLE-AS-IS

The one reading itself is right, and it cures the cylinder defect at every angle and ε that I tried. What stops the merge is the ray at the least ε. Taking the edge's charge away lets rays through that main set aside, and the walk then orders what they meet by advances that are good only to a roundoff over a cosine. Whole points and whole Booleans come out wrong where main has them right.

**MAJOR 1 is new and stands at [aa0a]. MAJOR 2 was known, and [aa0a] mends it. 5 MINOR, 9 NOTE.**

## Findings

### MAJOR 1. A point outside a thin wedge reads `In`, and a Boolean loses a block, where main answers both rightly. DEMONSTRATED

`crates/topo/src/solid_contain.rs` (`ray_crossings`, `PlaneCross::t`), `crates/topo/src/ray_walk.rs` (`first_count_as`), reached through `edge_meets` / `census::RayPass`.

A schedule ray runs nearly along the sharp edge of a wedge prism and passes 11 ε to 100 ε off it. The head now places that gap, rightly, past the band. So the ray goes on to cross the wedge's two faces, which lie closer together there than the rounding of their own advances: `t = -offset / (d·n)` moves by `u·D / (d·n)`. `first_count_as` orders the two by `t` against the band, with no slack for a planar face (a curved root carries one, `offer_root`), and its doc says the order holds "to a rounding far inside the band". The exit is read before the entry, and the count answers `In`. Main's charge on the edge's gap put `u·D/s` on the same ray and set it aside, and the next ray answered.

The order defect is main's own: main has it too, at a lower rate. **What the unit does is take away the guard that hid most of it.** It is also the counterexample to the PR's reason for leaving the advance uncharged ("anything else it meets there is in band of the edge", and `RayPass::along`'s doc): what the ray meets here is 11 ε to 100 ε from the edge.

**It stands unchanged at [aa0a]**: every count of the head below that I ran again is the same there (all but the two at the origin for 1e-9 and 1e-6), and so are the lost blocks. The mend moves the place of an edge that waits. Here the edge is read clear, and nothing waits.

The command is `CAD_TOLERANCE_EPS=<ε> revneedle ray 20000 3 <far>`, an example over `point_in_solid_faces` built in release in both trees. The bodies are a triangle `(0,0) (1,-w) (1,w)`, extruded and turned, with `w` log-uniform up to 0.1 and vertices up to `far` metres out per axis. "Wrong" is the whole answer, all 16 rays allowed:

| ε | vertices out to | main wrong of 20,000 | head wrong of 20,000 | right on main, wrong on head | wrong on main, right on head |
|---|---|---|---|---|---|
| least | the origin | 4 | 564 | 560 | 0 |
| least | 1 m | 9 | 638 | 629 | 0 |
| least | 300 m | 404 | 1,957 | 1,553 | 0 |
| 1e-9 | the origin, 1 m | 0 | 0 | 0 | 0 |
| 1e-9 | 300 m | 14 | 26 | 12 | 0 |
| 1e-6 | the origin, 300 m | 0 | 0 | 0 | 0 |

- **Which wedges.** With vertices out to 300 m at the least ε, the half angles run up to 4.3e-4. At the origin they run up to 1.8e-6. The points are metres outside, not near the boundary.
- **Whole Booleans.** `CAD_TOLERANCE_EPS=1.37e-12 revneedle bool 300 3 300` takes the same wedges, finished at tier 3, and a 0.1 m block with a corner at the point. In 20 of 300 cases main gives `union` 2 solids and `block - wedge` 1 solid, and the head gives **1 and 0**. The block is lost from both, with no refusal. Main loses the block in 7 of the 300, all lost on the head too.
- **Near an end of the wedge's edge, [aa0a].** Of 20,000 points at the least ε aimed there, main gives 132 wrong (vertices at the origin) and 302 (out to 300 m). [f352] gives 221 and 567, and [aa0a] 195 and 492. So the mend takes back 101, and leaves 294 that main reads rightly, 191 of them with the ray within 10 ε of the edge's line. I took apart 181 of the cases where the edge waits. In at least 161 of them **both faces are counted before the place where the edge waits, in the wrong order**. The mend's argument is about one face against the edge, and says nothing of two faces against each other.
- **One case taken apart** (index 1194 of the first row). The edge is 13.2 ε off and is read clear. The two faces have cosines ±5.22e-11 and are read at advances 1.729024 and 1.729025.
- **The order by itself.** On the same kind of draw, the `f64` advances of the two faces order definitely, and wrongly against exact arithmetic, in 1,617 of 19,304 pairs at the least ε.

Confidence: sure of the wrong answers and of the regression. Sure of the cause for the case above, and likely for all of them.

### MAJOR 2 (known: the implementer's own finding). An end that waits is ordered by its rounded `along`

`solid_contain.rs` `edge_meets` (`meets.wait((faces, along), ..)`, and `Met::span: (along, along)`). Reported to me while I worked as 6 of 24,000 single rays, each start read rightly by the whole door. What I can add:

- **It reached whole answers.** I put the bare `along` back into [aa0a] and drew first rays of the schedule through an edge's line, 5 ε to 5,000 ε to it, most of them 1 ε to 10 ε from an end. At the least ε, 26 of 202,629 whole `point_in_solid_faces` answers read `In` from outside, on the L, the square, the thin plates and the hexagon.
- **[aa0a] mends it.** The same draws there give 0 wrong rays and 0 wrong whole answers, and so do 835,000 in all (two ε, vertices at the origin and out to 300 m). In 306,000 more, aimed up to 14 ε off the edges at three ε, there is none either.
- **The first statement** (a face counted before `along − ε/sine` is one that the ray crosses before the edge) held for one face against its edge in everything I drew. It does not order the edge's two faces against each other: MAJOR 1.
- **The second statement** (a met edge stands for its faces' crossings by name) holds by reading: `ray_crossings` puts half a crossing at each face's own `t`, so `along` orders none of them. No met edge was among the wrong wedge answers that I took apart.
- **Other pairs that rest on `along`** (a met edge against its own ends, against the start, or against a face at no small angle): these lie Kε apart across the ray, and the order's error is a roundoff across. By reading, and nothing drawn contradicts it.

### MINOR 1. A point 10.05 ε to 10.6 ε from the boundary can lose its answer. DEMONSTRATED

`edge_meets` drops an edge as behind the start where `ahead`, the start's distance off the edge's line, is below −Kε. Main asked the same of the advance. An edge that lies more than Kε behind along the ray, and less than that across, is now met or waits, so the ray is set aside. In 446,000 points about prisms' edges and corners, at the three ε, **10 points that main answers are refused by the head, and none the other way**. The eight of them that I ran again at [aa0a] are refused there too. All ten are from 10.05 ε to 10.6 ε off the boundary, in a shell where main already refuses about one point in nine. The PR body gives the ends that wait, and not that a whole point can go unanswered. Confidence: sure.

### MINOR 2. Three of the ray's readings can be dropped or thinned with no row, or one distant row, going red. DEMONSTRATED

- `RayPass::gap` read from one pair of points only: nothing red.
- `RayPass::inside` read from the ray's origin only, without `far()`: nothing red.
- The start's reading dropped from `edge_meets`: nothing red in `solid_contain::`, `census::` or the family rows. One row elsewhere holds it, `side_reader::aimed_ray_tests::a_ray_started_before_its_origin_reads_what_lies_between`.

The first two exist only for a box, where `meet_readings` intersects them. So no row says what they buy, and a later reader can take them out. I ran at least 242 rows for each, and not the whole crate. Confidence: sure for the rows named under "What was executed".

### MINOR 3. `UnitVec3::cross` promises an accuracy that no row in its own crate holds. DEMONSTRATED

`crates/geom-core/src/linalg/unit_vec.rs`. The doc says "good to a few roundoffs of its own length at any angle". With the plain cross put back, all 241 `linalg` rows of geom-core pass. The rows that go red are in geom-brep and topo. No row states what the `Dual` tangent, the symbolic form, an antiparallel pair or a signed zero gives either. At [aa0a] the posed reading joins three of geom-core's tables. By reading, those hold its form, and its value against the plain formula at a few open angles, which the plain cross would pass too. Confidence: sure at [f352], likely at [aa0a].

### MINOR 4. The skew walls' touch point is uncharged and unheld, and at the least ε it is off by more than the band. DEMONSTRATED on a copy of the formula

`census/point.rs`, `Skew::at`. The place along the first axis is a quotient by the sine. Just past the angle at which `κ_rel` decides (4e-6 rad), it is off by up to 80 ε with axes 1 m out, and 1.2e4 ε with axes 300 m out. `skew_cylinders` then places it in both faces as if exact. At 1e-9 it is within 0.5 ε. Main's was far worse, so this is no regression. The row added at `1b98c0a740`, which I read, holds the gap alone: it reads walls of no radius, and neither `kappa` nor `at`. Confidence: sure of the figures, likely that a wrong in-face answer can follow.

### MINOR 5. The slow set still names a row that this branch deletes. BY-INSPECTION

`.config/nextest.toml:5302` (and the timing comment at `:4210`) names `solid_contain::near_parallel_rows::a_ray_that_a_straddling_start_ends_is_no_answer_over_the_box`. No such function is left at [f352] or at [aa0a]. `scripts/check-slow-set-names.py`, which `ci.yml` and the nightly run, fails on an entry that matches no test. The checks at [f352] were skipped, the PR being a draft, so nothing there has said so. Confidence: sure that the entry is dead, likely that CI goes red on it.

### NOTES

1. **"So fewer points need a second ray" (`work/inside/log.md`) holds at the least ε only.** Over my 40,000 points a line, the rays set aside go from 16,480 to 17,798 at 1e-9 and from 18,398 to 20,506 at 1e-6. At the least ε they fall from 20,982 to 17,047. Those are rays drawn close to edges.
2. **The strict form of C2 fails by a hair.** In 21,000 poses at the least ε, 140 that main decides rightly are refused, each within 0.52 ε of a threshold and most within 0.05 ε. That is `u·D` against ε at the floor, and it falls both ways.
3. **Axis origins 1e6 m out, at the least ε.** The head still reads 698 of 7,000 poses on the wrong side (main 1,180). The distance's own roundoff there is 85 ε. It is far outside the session box, and I did not check whether a door refuses it.
4. **C5.** Over boxes of points and of a height, no whole answer moved, but a few rays did: 235 answered on main are set aside on the head, and 131 go the other way, of about 64,000. None is wrong. These are lost certificates of single rays, and other rays of the schedule cover them.
5. **The property of `a_ray_that_a_straddling_start_ends_is_no_answer_over_the_box` still holds**: I ported it, and it finds nothing at the three ε. No row left states it (a settled box whose member's ray has no answer). Its nearest neighbour asks only of members that answer.
6. **The removed row's old outer-corner pose now answers `Out`, settled, over the whole box**, which is right. So moving the poses was needed.
7. **The foot at the pose stays as it was** (disclosed). `CommonPerpendicular` now reads its gap between stored origins and its foot from the pivots. In the Booleans I ran, nothing acts on both and disagrees.
8. **README.** The new sentence lets a family be held "of its exact value where the reading turns on a stored direction's last bits". It is true of the two families, and it names a test and no charge, so it opens no way round the rule. But whoever adds a family judges for themselves when it applies.
9. **`scripts/gates/bare-rounding-sites.tsv`**, which the implementer's brief names, no longer exists. The allowlist gate is green at the head (173 sites).

## The claims

| Claim | Result |
|---|---|
| **C1** cross and sine at any angle | **Stands (executed).** The worst error of the vector is 2.8 u relative, from sine 1 to 1e-15, parallel and antiparallel, against exact arithmetic (the plain cross: 1e15 u). At [aa0a] the symbolic form is the plain cross again, and in every session I built it decides as often symbolically as the plain cross does, at 64 terms and at 4,096. At [f352] the longer form cost one symbolic decision in two on deep chains at 64. `Dual` tangents agree within 4e-15. `gap`, `ahead` and `inside` are within 2.2 u·D over 180,000 passes. |
| **C2** no pose on the wrong side | **Stands (executed)** in the box and with axes slid 3,000 m: 0 of about 61,000 poses opposite (main about 5,000). "None main decides rightly is refused" fails within half an ε of a threshold (NOTE 2). |
| **C3** gap and foot told apart | **Stands (executed)**, on 239 pairs of near-parallel rods and nests, 717 Booleans, at the three ε. None that main builds is refused, none has another volume, and `V(A−B)+V(A∩B)` and `V(A∪B)+V(A∩B)` hold. At the least ε main **panics** on 22 of the pairs, where the head builds or refuses. |
| **C4** the ray | **Falsified** at [f352] by MAJOR 1 and MAJOR 2, and at [aa0a] by MAJOR 1. MINOR 1 at both. For bodies with no small dihedral it stands at [aa0a]: 1,141,000 points about L, square, thin-plate and hexagon prisms, no wrong whole answer and no wrong ray. |
| **C5** boxes | **Stands (executed)** for whole answers. Single rays lose a few certificates (NOTE 4). Nothing wrong. At [aa0a], 3,000 boxes at 1e-9: whole answers as main's, none wrong. |
| **C6** `Skew` | **Stands (executed on a copy of the formula, code read)** for the gap and `κ_rel`. At the least ε main's gap is off by up to 1.5e3 ε and reads the wrong side in 205 of 1,500 poses, and the head in none. The touch point: MINOR 4. |
| **C7** README | **Stands (read only)**, NOTE 8. |
| **C8** what went | **Stands (executed in part)**: `decide_past_between` has no caller left, and the old poses' new answers are right. One property is no longer stated (NOTE 5). The new poses of `a_box_is_not_read_past_a_corner_that_stops_a_member` still guard what the row names: a waiting end that leaves out one of its two faces' crossings, either one or both, turns it red. The slow set names a row that is gone (MINOR 5). |
| **C9** siblings | More exist: see below. |
| **C10** rows go red | **Falsified in part**: MINOR 2 and MINOR 3. |

### C9: siblings in other shapes, by reading

The new row at [aa0a] lists seven. Of those:

- **`NodeCapLine` (`vtxfac.rs`) can take a side wrongly past the band, by its formula.** I read a copy of it against exact arithmetic for normals 11 ε over the arm apart and more, 4,000 draws a line. At the least ε and an arm of 1 m, 973 come out opposite, off by up to 2.6e6 ε. At 1e-9, none at 1 m, 68 at 10 m and 1,031 at 1,000 m. At 1e-6, none. The row says that no wrong answer is known. I built no body that reaches it, but this one should be ranked by the arithmetic.
- **`plane_plane_section` can put its line off both planes** by the same tilt over the arm. By reading.
- **The other five: no, by reading.** `MovedRay` signs a cosine that is near ±1 where the planes are apart. In `two_sided` the tilt acts on the pair's own short gap. `line_line` places, and has its row. `axis_distance` charges its rounding. The corner's score picks a chart.

**What the row misses.** The first of these is of the very shape that it searched for, a cross normalised in the same function. None is this unit's to fix. The first three decide something near parallel.

- `topo/src/shell.rs:5620`, `walls_cross`: the line is `UnitVec3::along(cross)` of the walls' normals, and the crossing of two walls is `(r_a − k r_b)/det` with `det` the squared cross. It decides `MovedWallsOverlap` and `BesideJoint`.
- `topo/src/offset_axial.rs`: `sin_d = sqrt(1 − cos²)` decides `OffsetAxialRead::Azimuth` near tangency.
- `topo/src/solid_contain.rs`, a planar face's advance: MAJOR 1.
- Places, and not decisions on the cross: `topo/src/offset_derive.rs` (a line's shift over the squared sine), `topo/src/draft.rs` (the pivot over the squared slope), `step-import/src/snap.rs` `two_planes`, `geom::Line::closest_params`.
- `sqrt(1 − c²)` as a sine: `geom-brep/src/extent.rs`, `least_draft.rs`, `curve_pair/polish.rs` (`one_sided`), `pair_section/circle_torus.rs`.

### C10: what I planted

At 1e-9, over the geom-core `linalg` rows, the geom-brep family and cylinder rows, and 187 topo rows (`solid_contain`, `segment_fuzz`, the families, census points and records):

| Planted | Goes red |
|---|---|
| plain cross in `UnitVec3::cross` | `a_nest_at_a_small_sine..`, geom-brep's `every_family..`, `a_rays_pass_of_an_edge..` |
| plain cross in `RayPass` alone | `a_rays_pass_of_an_edge..` |
| plain cross in `common_perpendicular` alone | `a_nest_at_a_small_sine..`, geom-brep's `every_family..` |
| plain cross in `Skew` alone | nothing at `f352de6e31`. `1b98c0a740` adds a row for it (read, not run) |
| the edge's far end against the wrong side | 12 rows |
| both ends against the wrong side | 5 rows |
| `off_ray` and `off_line` exchanged | 21 rows |
| `ahead` as an advance, not a distance | the family row alone |
| the start's reading dropped | none of these; one in `side_reader` |
| the gap from one pair of points | nothing |
| an end's reading from the ray's origin alone | nothing |
| a waiting end that leaves out its first, its second, or both faces' crossings | 2 rows, each of the three |
| `within` read as the bare `along`, in [aa0a] | my own draws, 26 whole answers. I did not run the rows |

## Deviations from `briefs/crossing-lines-gap.md`

- Whether one form serves all three readers: answered in the PR body, with what differs. Reported.
- "List the readers, and say which value each one acts on": done in the body. Reported.
- The gate rows in `bare-rounding-sites.tsv`: the file is gone. SILENT, harmless.
- The slow set's entry for a deleted row (MINOR 5). SILENT.
- "A body that main builds and you refuse comes to me before it lands": the body does not mention the points that lose their answer (MINOR 1). SILENT.
- Slow rows after the freeze: disclosed.
- Notes on the neighbours' logs: written, one of them overstated (NOTE 1).

## Style

I exercised Q1, Q2, Q3, Q4, Q5, Q7 and Q8. For Q6, see the deviations. The three that matter most are marked **[most]**.

1. **[most]** `crates/topo/src/census.rs:17530` (`RayPass::of`), `crates/geom-brep/src/extent.rs:2325` (`common_perpendicular`), `crates/topo/src/census/point.rs:983` (`Skew::of`). Q1, sure. The common perpendicular of two lines is read three times: cross, its length, a gap along it, and a foot over the sine. The feet have three spellings, `w×a₂·cross/sin²`, `w·(a₂×n)/sin` and `(q−o)·off_line/sine`. The brief asked for one reading and where it lives. What is shared is one line of it, the cross. The next defect in the rest will be mended in one of the three.
2. **[most]** `crates/topo/src/solid_contain.rs:3746`, `edge_meets` and `EdgeMeets::vertex`. Q1 and Q7, sure. "Behind the start" now has two rulers in one function: an edge's is a distance across (`off_start`), and a vertex's is an advance (`behind`). Both go through one decision name and one reason string, and `offer` asks a third time, by advance. MINOR 1 is where the first two part.
3. **[most]** `census.rs`, `RayPass::along`'s doc at [f352], and `ray_walk.rs:652`, `first_cluster`'s. Q2 and Q5, sure. Two comments carry the soundness of every order along the ray: "what else it meets there is in band of the span", and "at `f64`, to a rounding far inside the band". Neither is enforced or tested, and MAJOR 1 falsifies both. [aa0a] takes the first out and leaves the second. The class is prose that stands in for a slack. I would look at each `push_span` whose span is a single point.
4. `geom/src/curves/conic/polynomial.rs:141` (`along`), `geom-brep/src/pair_section/cylinders.rs:685` (`bisector_normals`), `topo/src/lean.rs:183` (`off_axis`). Q1, likely. Each reads a cross or a bisector through a sum and a difference, so that nothing cancels. `UnitVec3::cross` is one more spelling, and none names another.
5. `solid_contain.rs:3834`, `Met { at: along, span: (along, along) }`. Q7, likely. For a line edge the span is now always its place twice. A field that repeats another says that there is a width where there is none.
6. `solid_contain/edge_gap.rs:146` and `:176`, `Start::Straddles` and `start`. Q4, likely. The enum and its long doc now serve curved edges alone, and nothing here says so. The comment "No proof is given that a box whose near end is not shown behind reads as the members" stands, while the row that probed it for lines is gone.
7. `solid_contain/edge_gap.rs:211`, `off_start`'s reason string. Q2, likely. It is written for an advance ("at a passage's near end (`start`)"), and an edge's distance across now logs it too.
8. `geom-core/src/linalg/unit_vec.rs:404`, `cross`. Q1 and Q7, likely. An inherent `cross` on `UnitVec3` beside `Vec3::cross` means that `u.cross(v)` and `u.get().cross(v.get())` differ by up to `1/s` in accuracy, and no type or lint says which a site meant. `RayPass::of` uses both within three lines. Many sites still take the second between unit directions (`shell.rs`, `vtxfac.rs`, `intersect.rs`).
9. `geom-core/src/test_support.rs:720`, `exact_pass`, and `census/segment_fuzz.rs:95`, `Exact`. Q1, likely. There are two exact oracles of how two lines pass, in two crates, over the same `Dyadic`.
10. `geom-brep/src/admission_family_rows.rs:280` (`nearly_parallel`) and `topo/src/admission_family_rows.rs` (`leaned`). Q1, sure. The same draw, leaning one direction off the other by `least.powf(|cs.0|)`, is written twice, and the harness that both use is already shared.
11. `census.rs:17570`, the doc of `line_passes`. Q8, sure. One line runs on past the wrap ("([`LinePass`]). A caller asking of some faces hands the"), and the module doc of geom-brep's family rows has another. Elsewhere in the diff, lines stop short in mid-paragraph.
12. `census.rs`, `line_passes` and `RayPass::of`. Q7, unsure. `top` travels beside the `Ray` as a loose length and is read only at a box, where `meet_readings` does not return its first reading. Nothing in the signature says so, and MINOR 2 shows that no row notices.
13. `solid_contain/waiting_rows/on_demand_against_first_rows.rs:761`, `a_box_is_not_read_past_a_corner_that_stops_a_member`. Q3, likely. The row hangs on poses found by search, at 16 ε and 14 ε. When a reading moves, `member.is_err()` fails, as it did in this unit, and a new pose is searched for. It does go red then, which is good. But its name states a rule, and it holds two points of it.
14. `extent.rs:2323`, `common_perpendicular`'s doc, at [f352]. Q2, unsure. It argues why the gap uses stored origins and not pivots. The doc of `cylinder_axes_coplanar` argued the opposite for the same length. [aa0a] deletes the second, but the reasoning is the kind that comes back.
15. `work/oneround/a-quotient-by-a-decided-sine..md`. Q5, likely. The closing note says "no quotient, and no charge". The advance is still a quotient, and still decides an order.

## What was executed, and what was only read

- **Executed, in release, both trees**: 446,000 points against the whole door and the first or all 16 rays; 1,141,000 [aa0a] more about prisms with no small angle; 120,000 wedge points and 160,000 [aa0a] wedge ends; 300 wedge Booleans in all three trees, and 5,000 more by the edge's ends (main loses the block in 13, [aa0a] in 25); 6,000 boxes, of which about a quarter panic in my own fixture on both trees and count for nothing; about 81,000 cylinder poses, 20,000 of them 1e6 m out; 180,000 ray passes (head alone); 717 rod Booleans.
- **Executed, debug, [f352]**: 14 plants at 1e-9: 11 over the rows named at C10, with 55 rows of `side_reader` and point containment more for the three that stayed green there, and 3 over the 13 waiting rows. The same rows green with nothing planted. The near-parallel and waiting rows green at 1e-9, and the ported box row and the old poses at the three ε.
- **Copies of a formula, not the code**: the `Skew` figures, the order of two advances, and the relative error of the cross.
- **Read only**: C7, C9, the row at `1b98c0a740`, the deviations and the style section. The branch has two later commits, to `9f1f3092dd`, which change comments, one row's draw and the seven sites' row. I only read them. The row there now says of `NodeCapLine` and `plane_plane_section` what I say above, and still lacks `walls_cross`.
- **Not run**: the new rows of [aa0a], the whole fast sets, the slow rows, clippy, and the gates other than the bare-rounding allowlist. The implementer's runs were not repeated.
- **Limits**: at [f352] I drew 1,270,000 rays about the same prisms and found none of the known defect, because almost none ran through the edge's line. The later draw was shown red by the plant. My thin wedges are prisms with one sharp edge. I did not try a sharp edge between curved faces, or an aimed ray (`side_reader`) past a wedge.

## Rows worth keeping

**The deleted box row.** `a_ray_that_a_straddling_start_ends_is_no_answer_over_the_box` from `ac545d3f15` (`near_parallel_rows.rs`), with `one_ray`, compiles and passes at [f352] once its places are taken from the new reading. This also mends MINOR 5:

```rust
.filter(|p| p.read.gap < 10.5 * eps && p.read.along.is_finite())
// Where the start stands Kε and ε before the passage, across the edge.
.flat_map(|p| {
    let (at, slope) = (p.read.along, p.read.along / p.read.ahead);
    [at + 10.0 * eps * slope, at + eps * slope, at]
})
```

**The wedge.** This is the draw behind MAJOR 1. `turned_onto` stands for the rotation that takes the local direction `d` to the schedule's first ray, which `near_parallel_rows` already builds for its L.

```rust
/// **A point metres outside a thin wedge reads outside**, where its first ray
/// passes the wedge's sharp edge past the band and crosses both its faces
/// closer together than their advances' rounding. Red where two crossings are
/// ordered by advances with no slack for `u·D/(d·n)`.
#[test]
fn a_ray_past_a_thin_wedges_edge_does_not_order_its_two_faces_by_rounding() {
    let (tol, band) = (Tol::witness(), Band::linear(Tol::witness()).unwrap());
    let eps = band.zero();
    let mut rng = Rng::new(3);
    for _ in 0..2_000 {
        let w = rng.log_uniform(40.0 * eps, 1e-3);          // the half angle
        let h = rng.range(0.5, 2.0);
        let s = rng.log_uniform(12.0 * eps, 3e-2);          // ray against edge
        let az = rng.range(0.0, TAU);
        let d = [s * az.cos(), s * az.sin(), (1.0 - s * s).sqrt()];
        let across = normalize(cross(d, [0.0, 0.0, 1.0]));
        let off = rng.log_uniform(11.0, 100.0) * eps;       // past the band
        // The edge at (0, 0, z); the ray starts 0.2 m to 2 m before it.
        let at = [0.0, 0.0, rng.range(0.1, 0.9) * h];
        let q = sub(add(at, scale(across, off)), scale(d, rng.range(0.2, 2.0)));
        let turn = turned_onto(d, SCHEDULE[0]);
        let body = prism(&[(0.0, 0.0), (1.0, -w), (1.0, w)], h, turn, tol);
        let (inside, off_boundary) = by_hand(w, h, q);      // on the local numbers
        if off_boundary > 11.0 * eps {
            assert_ne!(whole_door(&body, turned(turn, q)), side(!inside));
        }
    }
}
```
