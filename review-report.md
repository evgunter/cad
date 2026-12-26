# Second review of PR 11018 at c10eb8b77fa

**Verdict: NOT-MERGEABLE-AS-IS.** 1 MAJOR, 5 MINOR, 5 NOTE.

The place, the seed's reading and the half-crossing rule held. In about 180,000 whole rays and 135,000 started ones at `f64`, on bodies the lane did not draw and at three ε, I found no wrong side that main does not also read (one ray's wrong count, NOTE 4, was replayed on both). The blocker is one mechanism. The search asks for the place to within ε/4 along the ray, and beside a shallow ray `f64` rounding cannot give that. So a member refuses where its box certifies, and rays that main reads are set aside.

"Certifies" below means: the box leaves nothing open and records what its `f64` middle records.

## MAJOR

**M1. A certified box of shallow rays holds members that refuse.** `curved_edges.rs:705-736` (`settle`), `:543` (`SETTLED`). DEMONSTRATED, and not on main.

- **What happens.** The place is known to about `1e-16 / sine²` along the ray. That passes ε/4 at a sine below about 6e-4 at 1e-9, and below about 2e-2 at 1.37e-12. Some members then settle nowhere (`unsettled`, `CarrierRead::Gap`, margin `Invalid`) and set the ray aside. The box settles from its own middle, reads the edge met, and leaves nothing open.
- **A pose.** The lens `prism([(0,0) b 0.5, (1,0) b -0.49], 1)` at 1e-9, aim (0.9123167800157146, -0.0922014577115227, -5e-9), `ray_at` normal (0.6644993468332971, 0.7379027380610492, -0.11806848529615348), moved ±1e-4 ε along (-0.6516739698252992, 0.7584992004294631, 0). The ray is at a sine of 5e-4 to the rim. Box and middle answer `Out` with nothing open; 8 of 201 members answer `SetAside`.
- **How often**, single rays on the lane's bodies at slopes 1e-5 to 0.3:

| ε | this PR: certified, with a refusing member | main, fewer draws at 1e-9 |
|---|---|---|
| 1e-9 | 4,833, 5 (all at sines 3e-4 to 5.4e-4) | 649, 0 |
| 1.37e-12 | 1,579, 11 (sines to 1.2e-2) | 682, 0 (same draws) |
| 1e-6 | 804, 0 | not run |

- **One edge at a time** (`passes`) it is 1 to 2 in 100 certified boxes, on arcs, ellipses, spirics and splines. Main has some there too: at 1.37e-12, on arc, two ellipses and spiric, 43 of 2,812 here and 20 of 2,982 on main, whose causes I did not trace.
- **How far it reaches.** For a whole point no member refused or changed side, since its next ray answers. At 1.37e-12, 20 of 763 certified points had a member that left this `Gap` reading open, and 5 of 776 at 1e-9. I did not drive a document to a wrong leaf.
- **Row**: `a_certified_box_of_shallow_rays_holds_no_member_that_refuses`, red here, green on main.
- **A direction for the cure**: the gap is flat at its least, so a place whose remaining step moves the gap by far less than ε reads the same verdict. Settling could ask that, with the uncertainty of the advance carried in `own`. Otherwise the box must leave a reading open where a member's search could fail.

## MINOR

**m1. The body's account of what turns from right to refused is incomplete.** DEMONSTRATED. It says 32 of 600,000, all near a corner, 0 along the edge. Mine, on 12 or 13 bodies, about chords and tangents:

| ε | whole rays compared | right → refused | refused → right | points changed |
|---|---|---|---|---|
| 1e-9 | 63,550 | 302 | 3,191 | 0 of 4,774 |
| 1.37e-12 | 58,938 | 1,390 | 1,767 | 0 of 4,425 |
| 1e-6 | 57,835 | 49 | 1,918 | 0 of 3,097 |

Two kinds are not the corner kind. Of 200 sampled at 1e-9 and at 1.37e-12, and all 49 at 1e-6:
- *No place settles* (M1's cause): 112 at 1e-9, 167 at 1.37e-12, 6 at 1e-6. 101 and 166 of the first two are more than 16 ε from any corner. Example: the boss, from (0.9369733020763494, 1.0919188625884598e-8, -0.34940092942358764) along (-0.3493017392387388, 5.2788038673775455e-5, -0.9370102945956438), 6e7 ε from a corner. Main reads `Out`. Row `a_ray_shallow_to_a_rim_is_read`, five rays, red here and green on main.
- *An edge met near K·ε, with one face's crossing outside the band*: 70 at 1e-9 (65 with no corner near), mostly spirics. Traced on several: the gap is 7 to 9.7 ε, one face crosses within the band, the other's nearest crossing is on another part of the body, and the edge is marked. By the ratified text an edge met in band counts and does not refuse, so this is not covered by the corner ruling.

**m2. The shallow box draw does not cast shallow rays.** `review_curved_sign.rs:260-278` (`Aims::Shallow`), `:354-359`. DEMONSTRATED. `ray_at` takes a face normal and casts 10° off it (`side_reader.rs:585`). The draw hands it the ray's direction. Over 400 aims the cast sines were 0.064 to 0.28, where the draw means 0.025 to 0.12. `whole` casts along x, so it is not shallow either. So "rays shallow to both faces" was never tested, which is why M1 was missed. The count row uses `ray_counts` and is truly shallow.

**m3. A ray that meets a spline edge can answer with a reading left open, at `f64`.** `solid_contain.rs:4687` (`near_edge`). DEMONSTRATED. A spline has no `clearance`, so the floor is zero and a crossing past K·ε reads `[0, gap]`, undecided, under `MetEdgeRepresents`. Of 250 rays each: rod 0.6 out of rod 1, 50 readings over 180 answers; ball less rod, 47 over 186; torus cut at x = 2.3, 30 over 192. It is the only open reading in 12, 8 and 5 of those. No box about such a ray can certify, against the title. Main leaves `SpanRead::On` open there instead, so this is no regression. The doc's "passed on the carrier's lower bound" is false for a spline. Row `a_ray_that_meets_a_spline_edge_leaves_its_crossing_decided`.

**m4. More of the search is held by no row than the body says.** DEMONSTRATED by mutants, over `topo`'s 127 `solid_contain` rows and the `sweep` rows less `a_box_of_rays_beside...` (except where said). With `near_edge` or the passage reading taken out these rows are green too; the body names a driven `editor-core` row as the red for the first, which I did not run. Beyond those, all green:
- the whole "halves the way left" branch taken out (all six `sweep` rows run);
- that branch without its halving test;
- `SETTLED` ten and forty times larger (ten: `topo` only);
- the comparison of the places settled from the seed's ends (`beside`); only their failing to settle is held;
- `near_edge`'s lower bound;
- an `Off` reading that drops what it left undecided (`passes`, `Reading::Off`). This is a soundness rule, so it most wants a row.

The body names one such rule. That rule is not idle: without it my draws read a farther pass 30 times for 13 on an arc and 52 for 14 on an ellipse, so a row can hold it.

**m5. The P2 row names one cause and there are two.** DEMONSTRATED. P2 is right for what it holds: no member refused or answered otherwise.
- *Its witness, traced*: up to 0.82 of the box a member's first ray is a graze and leaves nothing. From there its two crossings lie 5.6 ε apart, `Order` in band, which stays on the record when the next ray answers. The box answers with nothing open: its first ray is set aside too, and drops what it read.
- *A second cause is this PR's own*: M1's unsettled search on a member's first ray.
- `whole`'s record holds one verdict in the traced witness, so "a leaf would certify" there compares little but what is open.

## NOTE

1. **The search still starts from a wrong foot on some splines.** DEMONSTRATED at `passes`. A foot sought from the middle of a creased or cusped spline can stay at the wrong place, and a ray through the edge reads clear (7 of 400 creased, 67 of 400 cusped). Main does it far more (52 and 99). No body here has such an edge between two analytic faces.
2. **Second order over a box.** I found no certified leaf that rests on it. A member that ends at the edge's end is shielded by the vertex's own reading, and a wide advance leaves the order open. By reading, and by draws that found nothing.
3. **The other half of the curved ends row, now drawn.** 414 boxes ended just past the turn of a member's reading, on coins 10.6 to 18 ε thick, tubes of 12 and 25 ε, a cylinder, a half disc and a cut one. None answered on that ray. 229 whole questions answered, none wrong.
4. **On main too**: a ray 2e-7 off a cylinder's ruling counts a crossing 4.5e6 m away and nets +1 at 1.37e-12, with the same three hits on both builds. No point I asked was wrong for it.
5. **On main too**: `curve_pair/on_surface.rs:953` panics ("a circle's start is a point the caller holds on it") on a drawn ray at 1.37e-12.

## The body's claims

| claim | found |
|---|---|
| no wrong `f64` side | holds in my draws; the only wrong counts are main's (NOTE 4) |
| 32 right rays refused, all by corners | not so in general (m1) |
| no whole point changes | holds, 12,296 points, three ε |
| a clean box's members answer alike and leave nothing open | false (M1) |
| "shallow to both faces" was drawn over boxes | not cast (m2) |
| the whole question: no member refuses or answers otherwise | holds |
| one rule no row needs | at least five more (m4) |
| mutants: the search's start, the spline walk's drop | red, as said |
| no cost | nothing visible in 4,774 points a build; other work was running, so no fine figure |
| 300,000-ray tables, running-count controls, fast sets | not reproduced |

## Style

Questions exercised: Q1 to Q8, Q8 only over the two source files. The first two matter most.

- **sure**, Q5: `ray_at`'s parameter is a `normal`, and three rows pass a ray's direction (`review_curved_sign.rs:354-356`, `:535-570`, `:609-655`). The tracker row's "aimed at ... along ..." repeats it. Any probe built on `ray_at` may have the same slip.
- **sure**, Q2: `settle`'s stopping rule is four interlocking conditions, two of them explained by comments alone (`curved_edges.rs:715-726`).
- **likely**, Q7: `Approach` carries `near`, `on` and an optional `own` pair, and `passes` reads the ends at one and the gap at the other. Which place a reading belongs to is held by convention.
- **likely**, Q1: `near_edge` and `seed_is_past` ask the same question (past the edge, by a lower bound, else the foot's gap) and treat a spline differently. m3 is that difference.
- **likely**, Q5: `OneSided::prunes` has no caller outside a test here; it comes from PR 11234.
- **likely**, Q8: `curved_edges.rs` is 1,379 lines, the search a self-contained third of the code. It would read better as its own file.
- **unsure**, Q2: `near_edge`'s doc argues the count's soundness at more length than its code. The argument belongs to the met-edge pass.
- **unsure**, Q3: `a_ray_whose_nearest_place_is_lost_is_set_aside_undecided` pins the refusal at a sine of 1e-8, and nothing bounds how steep a ray may be and still be lost.

## Run, and not run

Run: 16 bodies of my own against implicit solids (torus cuts, tees, ball less rod, rounded puck, shallow lentil, a 40 ε rod, an 80 ε round, a moved tilted cut, others), chords, skewed chords, tangents and free rays; the three analytic-heavy ε runs left out the spline bodies, which had 300 rays each. 22 carriers one edge at a time. Boxes as above. 16 mutants. The three rows added here, on this head and on main.

Not run: a document driven to a leaf at these poses; symbolic scalars; the dual beyond the lane's own row, which passes; `editor-core`; the fast sets; the gates; `sweep`'s `all` binary (so the added rows ran as their own target). A cone's hyperbola: the cut does not build.

I read the first review's branch only after these findings: it holds rows and no report.
