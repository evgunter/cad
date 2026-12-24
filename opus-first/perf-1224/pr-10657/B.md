# Review of PR 10657 at 05a85f385 (merge base a21e4c18c): APPROVE-WITH-FIXES

No wrong inside or outside found. What must change first: the PR turns 3 rows and 2 gates red that are green on its merge base, and "answers the same" is false over boxes of points. No hosted check ran a test at this head: the PR is a draft, every lint, test and slow job is skipped, and "gate ok" is empty. The evidence below is all local.

## MAJOR
**M1. Five reds are the PR's own.** Demonstrated: red at the head, green on the merge base, same box.
- `editor-core a_tilted_cut_with_a_pocket_parts_and_is_never_a_flip.rs:180`: (20,44,63) against the pin (18,46,63). **Explained**: the leaves at lift offsets [-0.01875,-0.0125] and [-0.0125,-0.00625] ended `budget … undecided` on main and certify here; a third goes from budget to parted at `bool_glue_pairs`. Both certificates are true: f64 builds at 5 offsets in and at the ends of them have the nominal's 10/24/16 cells, and the volume is linear in the lift. Move the pin.
- `editor-core a_turned_discs_union_refuses_on_the_widened_copy.rs:92`, in the body's "not yet explained" list: main refuses `ShellWitnessExhausted` at the clear copy's disc; here the union gets past it and refuses later as `Escalated { SeamWedge }`. The row and its header need re-cutting.
- `editor-core revalue_corpus.rs:957 revalue_heat_sink_fins`, **not in the body**: a pinned red now passes, because the plane test it parts at is off the log. The pin and `work/inlane/under-the-apart-move-heat-sink-fins-parts-at-a-point-exactly-on-a-plane.md` move with this PR.
- `scripts/gates/any-climb-pins.sh`: solid_contain.rs:2165, the marker no longer sits on the ladder at :2167.
- `scripts/gates/system-libm-calls.sh`: solid_contain.rs has 3 allow/expect scopes, pinned at 2 (the new `#[expect]` at :2125). Your brief lists this gate as red on main; on this merge base it passes.
- The other three rows on the body's list (nodes_values, filleted_box, three_sections) are red on the merge base too. `axis_projection`, listed as aborted, passes here.

## MINOR
**m1. The near read refuses where main answers, over a box (claim 5).** Demonstrated. solid_contain.rs:3242 `clear_of_left_out`, then :4682 `crosses_by_turn(..)?`. An edge to a face left out is entered `clear`, so its face is read by the turn of its loops; over a box the turn can straddle, and the `?` ends the ray. Main does not call that edge clear, takes the in-face walk, and answers. With only that marking off (my mutant 14) the refusals vanish and no answer goes wrong.
 - Seen for a cup, a half rod and a plate of holes: points of half-width >= 1e-2, and bodies that move by >= 1e-3; at eps 1e-6, 1e-9 and 1e-12; roughly 0.1-0.4% of points. Never at f64 (about 23,000 points).
 - No drive felt it (248 compared, below): the witness ladder has other points. So this is lost completeness and a false statement, not unsoundness. The statement is in the body ("Where reading every face answers, this answers the same", with one exception) and at solid_contain.rs:1953. The PR's own box row would go red with a cup in its corpus.
**m2. No row guards what F66 promises a drive.** Demonstrated. Two mutants survive topo's whole fast set (unit and integration) and the PR's sweep rows: the boundary answer not recorded (:2216), and a refused pass's escalations dropped (:2205). `a_box_that_reaches_a_faces_box_records_as_its_point` asks only an Out/Out point. The second row below kills both.
**m3. Other mutants no PR row or topo fast row sees.** Demonstrated: a ring box with no pad (face_boxes.rs:73; my oracle found a wrong answer in one run); the point entered by its low ends alone (`BoxReads::held`, 8 wrong answers in mine); a moved dual that keeps its boxes (over_base.rs:438); boxes read at another band; `past_reach` after the rays dropped (:2251). In bvh, a zero direction under a wide origin (ray.rs `run`, `o0 > hi` as `o1 > hi`), the arm the +x, +y and +z rays use for every point of width; I got no wrong answer from it.
**m4. The differential does not fail on a short box of the kind its header names.** Demonstrated. With the pad at 3 eps, about 50 in-band refusals of my f64 fixtures became answers, and the PR's sweep rows stayed green: `(Err, Ok)` is counted in `more` (a_points_side_reads_what_is_near.rs:168) and only printed. The pad is pinned only by a premise line in near_rows.rs:102.

## NOTE
- n1. Three or four new sweep rows cost over the 0.25 s limit and are not in the slow set: 0.25 to 0.60 s each, best of 3, on a busy box. Re-time on the gate.
- n2. `RayFaces::geo_of` is a linear find, and `left_out` calls it for every edge of every face read (:2100, :3242), so a ray down a row of n holes costs edges x n. By inspection.
- n3. One buried-box drive parts in "checks" where main parts in "choices"; same leaf, same refusal class.
- n4. The brief says ledger row F65; it is F66 (F65 is SCALAR's).

## Claims
1. **Holds.** My oracle: random CSG of boxes, rods, balls (one face and two lunes), cones and tori, 0-2 ops, scales 1e-2 to 1e2, out to 1e4 from the origin; points aimed so that schedule rays pass vertices, edges and silhouettes at 0 to 1e5 eps. 62 bodies, 12,815 definite points against a closed form: 0 wrong, and nowhere at f64 does near refuse where main answers. 18 further fixtures (lofts, swept elbow, sphere zones, slivers, 24-ring plate) in random poses, near against every: 0 differ. Also run at eps 1e-6 and 1e-12.
2. **Right in every case tried**; its cost is m1.
3. **Holds.** 3.0 M members in exact dyadic arithmetic, 2^±950, zero, sign-changing and MAX-wide brackets, starts behind: 0 missed, 0 late, tree equals item test. True infinities by inspection only.
4. **Holds** by inspection (`HeldBoxes` starts empty wherever a body changes; `stepped` keeps the same dual). A stale f64 move is caught by `a_finished_bodys_boxes_are_made_once`; a dual's by no row (m3). No threaded probe run.
5. **False at Interval (m1)**; holds at f64. No wrong answer took a refusal's place: the 7 near-only answers with a closed form were right, and no Interval answer contradicted f64. Dual and Sym only through suites and drives.
6. **Holds on what I compared**: 28 drives (rod, blind rod, pipe, ball, cone, torus, tilted prism, cup; cut, union, meet; one or two ops; tangent and 12-14 eps off) and 220 of a box buried in a cup or half rod: same certified, refused and split boxes. f64 builds inside the certified leaves of the 28 match the nominal's cell counts. I planned more; drives are slow. No spline tool.
7. **Holds**, by inspection of `plus_v_errors` (validate.rs:8722): a solid with no side read always carries a finding. My finished and fresh selections never differed.
8. **Partly.** 25 mutants. The PR's rows kill: no pad, short pads, a box dropped, a ray start lost, the representative dropped on a ray and at a point (so that open item is closed), edge not clear, stale f64 index, and 4 of 5 beam mutants. Survivors in m2 and m3. "Side at infinity read again" also survives, as the body says; it changes cost only. A ray's bracket taken by one end survives, and I believe it is equivalent, the end being itself a member.
9. **Confirmed in direction and size**, on a plate of my own (callgrind, release, assertions off, 1 thread): 24 holes 484.7M to 407.6M (-15.9%); 99 holes 1,837M to 1,602M (-12.8%). `complex_side` on main is 276M of that. Building the plate itself costs +2%, against the stated +0.6% for `extrude`. A 60-cut chain: 6.1-6.9 s to 4.8-5.1 s.

## Ratings
- Idiom and structure 4: `Indexed` ties a body to its boxes by type, and the prune sits in one place; the two-mode `reads_near()` branches cost it a point.
- Test quality 3: good pins on work done and a real differential, but m2, m3 and m4.
- Honesty of docs and comments 4: the body states its gaps plainly; m1's sentence is wrong and heat_sink_fins is missing.

**Deviations the body does not report**: m1, the heat_sink_fins pin, the two gates, the +2%.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Most important first.
- **`SweepKnobs`' doc is now false** (boolean/reduce.rs:237), Q4, sure: "Production entries always pass `SweepKnobs::default()`"; production now passes `SweepKnobs::over`.
- **`EdgeMeets.lines` no longer holds what its doc says** (solid_contain.rs:3043, filled at :3246), Q4, sure: "the line edges between two planar faces", but any edge to a face left out goes in, arcs included, and :4600 reads it as "read exactly".
- **`point_in_solid_faces` is two procedures in one body** (:2188, :2204, :2216, :2251), Q7, likely: four `reads_near()` tests, and `past_reach` tried in the pre-pass for one mode and after the rays for the other. side_reader.rs:694 is a fifth. The same may recur wherever a selection comes in both kinds.
- **Two ways to a selection's ball** (`QueryFaces::ball` :2008 and `selection_ball`), Q1, likely: they give different windows, and a comment explains why that is fine.
- **Five types for one index** (`FaceBoxes`, `BodyBoxes`, `HeldBoxes`, `Near`, `Indexed`, with `BoxReads` beside them), Q7, unsure: I had to draw it to follow it.
- **`BoxReads` is a table of fn pointers so that a door "states no bracket bound of its own"** (face_boxes.rs:287), Q2, unsure: it reads as a way round the bounds census rather than through it.
- **The fuzz rows assert no tally** (:192, :216), Q3, sure: a sweep that answered nothing would pass, and the inside-out exception is counted as `refused`, which hides how often it is used.
- **`note_read` counts faces and loops in one number** (:1913), Q7, unsure: the pins compare sums, so one could rise as the other falls.
- `a_face_with_no_cover_refuses_every_query`, Q3, likely: stays green with the poison box pruned, since the ball refuses first; it does not test "a poison box is never left out".

## Ran, and did not
- fmt, `clippy --all-features --all-targets -D warnings` (bvh, topo, sweep) and `work.py lint`: clean. All gates: the two in M1 are the only failures.
- topo unit rows (fast 5,141 pass, 129 ignored; 102 topical slow, 1 known red), topo and bvh integration fast sets: green. These ran on the head plus my env-switched mutants, all off.
- sweep: 3,880 of 4,976 pass, the whole fast set among them; 7 red, all red on the merge base. editor-core `all`: 3,832 of 4,198 pass; every red but M1's is red on the merge base.
- Not run: about 1,090 slow sweep rows off topic, about 350 slow editor-core rows, editor-core's unit rows, and a few slow rows over my time cap. The demo tour builds; I stopped its tests at 11 of 123, all passing, the certified cells at the default eps among them, with `tour_runs_green_at_default_eps` still running after 7 minutes.
- As a user (release, sweep and topo's public API): cup less a side bore, cup and post, a buried pocket, two cups apart, a moved cup bored, a chain of cuts. All built, all placed right, nothing in the API to learn.

## Rows worth keeping (a sweep test; the first is red at the head, the second green and red under both m2 mutants)
```rust
let bowl = sweep::test_support::bowl_at::<Interval>(tol);
let wide = |p: [f64; 3], w: f64| Point3::from_array(p).map(|x| Interval::from_bounds(x - w, x + w));
let q = wide([-0.411_356_556_483_937_04, 0.633_867_378_059_171_1, -0.822_713_161_379_398_8], 1e-2);
let (every, near) = point_in_solid_both_ways(&bowl, &[q], band, tol).remove(0);
assert_eq!((&every, &near), (&Ok(C::In), &Ok(C::In)));
```
```rust
let brick = at_rest(&brick::<f64>((-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0), tol), tol);
let asked = |z: f64| {
    let ask = || point_in_solid_near::<f64>(&brick, &[Point3::new(0.1, 0.2, z)], band, tol).remove(0);
    ask().ok(); // the boxes' own record is made
    let log = Bracket::open(); let side = ask(); let log = log.finish();
    let read: Vec<Sign> = log.verdicts.iter().filter(|v| v.predicate == SolidPointRead::Read.erased()).map(|v| v.sign).collect();
    (side, read, log.escalations.len())
};
assert_eq!(asked(1.0), (Ok(C::OnBoundary), vec![Sign::Zero], 0));
let (side, read, escalated) = asked(1.0 + 3.0 * band.zero());
assert!(side.is_err() && read.is_empty() && escalated > 0);
```
