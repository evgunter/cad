# Review of PR 10435 at `518a6847c02`, label `p`

**Verdict: APPROVE-WITH-FIXES.** No loop was read the wrong way in anything I ran. Finding 1 is a new, undisclosed refusal. Finding 2 falsifies the PR's count of what the search misses.

Rows: branch `scalar/review-loop-turn-p`, commit `81cd0818ed1`. Four rows are red on purpose (findings 1 to 4) and the rest are green. Run `cargo test -p topo --lib review_p` and `… an_unread_ring_beside`.

## Findings

**1. MINOR, DEMONSTRATED, sure. The merge now refuses a face whose outline is known, because a thinner ring beside it does not read.**
- `merged_outline_ring` (`merge_faces.rs:3553`) returns `Escalated { LoopTurn }` at the first unread loop.
- Main collected every verdict and answered with the one positive loop. A Zero ring counted only where no loop was positive.
- Row `an_unread_ring_beside_the_one_outline_does_not_refuse_the_merge`: a triangle of side 4 with a triangular hole 0.5, 0.9 or 1.5 ε high. Base gives `Ok(None)` for all three. Head refuses at 0.5 ε, where the row stops, at ε 1e-6, 1e-9 and 1e-12.
- The new doc's reason is "since it may be the outline" (`:3514`). That fails where another loop is definitely positive, since a face has one outline.
- The PR body does not mention the change.
- I rate it MINOR because the hole is itself within the band and I have no public body that reaches it. If you count any refusal that main did not make as MAJOR, this is the one.

**2. MINOR, DEMONSTRATED, sure. The one that matters most. The search misses far more than the PR says, on shapes it did not count.**
- The PR says 46 of 5,291 missed, the farthest 1.10 ε. I drew 611 simple thin loops of my own families and held them against a branch and bound:

| family | met | refused | refused with a point ε off | deepest |
|---|---|---|---|---|
| star, narrow points | 100 | 50 | 41 | 1.87 ε |
| corridor to a pocket of short edges | 100 | 55 | 47 | 1.78 ε |
| cross of thin arms | 92 | 83 | 30 | 1.55 ε |
| comb | 20 | 4 | 4 | 1.16 ε |
| spiral | 100 | 31 | 3 | 1.04 ε |
| wandering ribbon | 99 | 6 | 1 | 1.04 ε |
| triangle, kite | 100 | 30 | 1 | 1.07 ε |

- That is 127 of the 259 refused.
- Fixed row `a_star_with_narrow_points_reads_off_its_middle`: a 9-point star whose centre stands **3.0 ε** off every edge is refused from both corners tried and backward, with points 60, 400 and 4,000 ε long. So is a 5-point star at 1.9 ε. Stars of 3, 20, 40 and 80 points read.
- Likely causes, by reading: a disc grown on an edge starts out in a narrow point, and `deepest`'s eight fixed directions seldom run along it. `others` counts an edge's own ends, so a pocket of short edges looks shallow and the corridor takes the four climbs.
- Main refuses these too (mean width in band), so nothing is lost against main. But DESIGN says "read wherever", and its *Not yet* does not name this gap.

**3. MINOR, DEMONSTRATED, sure. Whether a loop reads depends on the corner it is stored from and the way it is run.**
- Of my 100 stars, 18 changed between read and refused from another corner, and 23 when run backward. `deepest` takes its axes from side 0.
- Row `a_loop_of_many_edges_reads_from_every_corner_or_from_none`: 1,406 edges, a corridor 0.3 ε wide to a square pocket 37,417 ε (37 µm) across. It is refused from 3 of 16 starting corners. Past 256 edges the looked-from edges are stepped (`LOOKED`, `turn.rs:140`), and the pocket's five can fall between two steps.
- The turn itself never changed. Two faces that share a loop run opposite ways, so one can read and the other refuse.

**4. MINOR, DEMONSTRATED, sure. A single closed edge is refused up to about 2.8 ε wide, against the module's own bound.**
- An ellipse of semi-axes 1 m and `b`: refused at b = 1.05, 1.2 and 1.35 ε (also 1.4 ε in an earlier run) at ε 1e-9 and 1e-12, though its centre stands `b` off. It reads at 1.6 ε. At 1e-6 all read.
- `others` skips the edge itself, so its far side is never seen. By my estimate the ellipse's length bound is about 10% high, so the area does not read either.
- `turn.rs:71-72` says a missed loop "is thinner than 2ε in the mean". At b = 1.4 ε the mean width is about 2.2 ε.

**5. MINOR, DEMONSTRATED, sure (dev build, machine loaded). A loop of splines that nothing reads is about 70 times dearer than the PR's cost table shows.**
- One reading: 402 straight edges 0.53 s; 402 one-span quadratic splines **35.9 s**; 4,002 straight 6.5 s. The 4,002-spline reading did not finish in the time I gave it.
- The PR gives only straight edges. I have no release figure.

**6. MINOR, DEMONSTRATED, sure. Three guards have no row.** Each mutant left all 69 rows I ran green (loop reader, folded runs, self-check, merge winding, section, fate):
- the `π·ε²` for each edge left out, dropped from `moved_area` (`:1016`);
- the disc's area in `turn_said` (`:653`) set to 0;
- `LOOKED` cut from 256 to 16, so the later edges are never looked from.

**7. MINOR, BY-INSPECTION, sure. Only the Boolean reads `crosses`.** `merge_faces.rs:3553`, `chord_join.rs:951`, `splitting/finish.rs:1850` and `splitting/section.rs:225` drop it. A loop that crosses itself is there reported as two edges that come near, and the merge and the joiner tell the user to move them apart.

**8. NOTE, BY-INSPECTION, sure.** The split's and section's sentences name neither the edges nor that the margin is their distance. The payload has both.

**9. NOTE, BY-INSPECTION, likely.** The module's converse says "the region has no hole". Once a bridge edge is dropped, an outer ring and an inner one leave a region with a hole, and its medial axis is no tree. The conclusion still holds: moving each point to its disc's centre sweeps the region once, so the winding goes to 0. The stated reason does not cover the case.

**10. NOTE, BY-INSPECTION, likely.** `beside` does not measure edges left out, so a believed point may stand nearer than ε to one. The proof then needs both runs of that edge to move together. The module does not say so.

**11. NOTE, sure.** DESIGN line 853 gives the area's threshold as ε times the length and omits `π·ε²` for each edge left out.

## Claims

1. **Held**, by reading, with note 10.
2. **Held** for the area, by reading. `dropped` bounds the extra cycles from above, and generously: an outer ring and one inner ring owe nothing extra. Converse: note 9.
3. **Not settled.** I read the callers and found no public door that hands over a loop wound twice. I did not prove there is none. Random self-crossing polygons are mostly read: 1,675 of 3,000 read only here, off the area, and `crosses` rarely fires.
4. **Held in part.** None of the 611 simple loops, nor 1,388 tilted ones, was called crossing. Two readings never parted in the turn. They do part in read against refused (finding 3).
5. **Held.** `piece_length` was no less than 400 chords on 600 random stretches of circles, ellipses and rational cubics (least ratio 1 − 7e-13, which is rounding). Spiric and periodic by reading only.
6. **Falsified as to the count** (findings 2 to 4). No loop refused here and built by main, except finding 1.
7. **Held for the turn, not for read against refused.** Which edges, discs and directions are tried decides whether an answer comes.
8. **Held for verdicts and escalations** at `f64` (the PR's row, green at three ε). Marks, K samples and the symbolic log not checked.
9. **Mostly held.** All the PR's read shapes read at `Dual64`. At a point box, 3 of about 122 loops differed from `f64` in read or refused; I did not record which way.
10. **Held as far as run.** `topo`'s unit suite, instrumented, outside the reader's own rows: 5,700 read by both, 19 only here, 30 by neither, **0 only by main, 0 the other way**. On 3,000 crossing polygons: 40 by both, 0 the other way. The suite was stopped at about 3,540 of 5,300 tests. `profile` and `sweep` were not instrumented.
11. **Not settled.** I could not raise the refusal publicly. A wedge cut where it is 0.6 to 25 ε thick, through split, section and eight Booleans, is stopped by earlier gates below 12 ε and builds at 12 ε. Base and head gave the same text throughout.
12. **Held as disclosed**: a thin inverted loop that main passes is now a defect. By reading and the PR's row.
13. **Not settled.** Seeds 5333 and 5564 not run. `folded_run_rows` pass at three ε.
14. **Held for ordinary loops, not for splines** (finding 5). A bar cut from a 400-edge gear: 7.1 s base, 7.0 and 9.5 s head. A 400-edge comb: 8.5 s base, 6.8 and 7.7 s head. That is noise on a loaded machine. Heat sink and die not timed.
15. **Held**, by reading, but for finding 2's missing *Not yet* and note 11. No planar door divides an area by a perimeter.

## Style

Exercised: Q1, Q2, Q3, Q5, Q6, Q7.

- **Matters most. Q6, sure.** The "46 of 5,291, farthest 1.10 ε" in the PR body and the tracker row has no committed row that takes it again, and it did not hold on other shapes.
- **Q5, sure.** `LoopTurnUnread::crosses` is documented as a point and the area disagreeing. It is also set where two points disagree.
- **Q7, likely.** About half of `turn.rs` is a search with ten or so tuned constants (`LOOKED_FIRST`, `PLACES`, `GROWN`, `GROWN_ON`, `CLIMBS`, `HALVED`, …), and it still misses a star's middle. One search for the deepest point, with a bound, would be easier to trust.
- **Q7, likely.** The point beside an edge reddens no row when removed, as the PR says. It is a third mechanism kept for its order.
- **Q2, likely.** `turn_said` compares with `2·ε²` where the disc's doubled area is `2π·ε²`. The code does not say why the smaller number.
- **Q1, sure.** `LoopTurnUnread` with both edges `Closing` is hand-built in `finish.rs`, `section.rs`, `join.rs` and `refusal_concision_chains.rs`. One fixture would do. The class: test payloads for new refusals.
- **Q1, unsure.** `scratch_distance`, `scratch_wound` and `breadth` each sample a curve at `SCRATCH_CHORDS` in their own loop.
- **Q3, likely.** The random rows draw shapes the search is good at, so they could not show finding 2.

## Executed

- The reader's, folded-run, self-check, merge, section and fate rows at ε 1e-6 and 1e-12, and the same set as the mutants' baseline at 1e-9: green.
- `sweep`'s thin-prism row at three ε: green. `verbs_shell`, `bool1_r2`, `m5_s10_face_sense`, `review_ring_clearance_r1`, `run_walls_built`: 104 passed, 1 ignored.
- `topo` unit suite in part, as in claim 10. One red, `every_withdrawn_tolerance_stays_withdrawn`: red on base too, and filed under `work/green/`.
- Nine mutants. Green: the three in finding 6. Red: piece length halved; a backward curve's angle not negated; winding threshold 0; `crosses` never set; the refusal names meeting edges first; edges run both ways kept.
- 1,388 loops in tilted planes up to about 100 m off, corners pushed 3 ε out of plane: none wrong, 20 differ from flat in read or refused.

**Not executed:** `editor-core`, `profile`, hosted CI, any release build, the parity and `revalue` rows, the gates and clippy.

## Deviations

- Disclosed: a step off an edge for a ray (better than the brief); check 6 reading thin loops (better); the symbolic log no longer seeing a turn as a choice (owes a follow-up if `revalue` is meant to see one flip).
- Silent: finding 1. The search's misses are disclosed but understated, and owe a tracker row and a *Not yet*, or a better search.
