# Review of PR 11369: a face is read at a point from every cell of it that holds the point

**Heads.** FROZEN = `11c311a4321`. NEW = `704dd35b082`. BASE = `f2434bd616c`. Everything ran at ε 1e-9 in `topo`'s lib test binary at opt 0. Each finding names the head that it ran on.

## Verdict: APPROVE-WITH-FIXES

The certificate holds on both heads, and main's does not. FROZEN still answers a wrong `Ok(true)` where two sides cross; NEW mends that, and I could not make the mend answer wrongly either way. The fixes owed are text and tracker matters: three statements in the PR body and row are false, and two sibling readings should be filed.

The probes are on `scalar/review-a-face-read-from-every-cell-oracle` (`f15ee5f33fd`, on NEW), in `crates/topo/src/census/review_{oracle,scenes,delta}.rs`. They print and mostly do not assert, so they are not rows as they stand.

## Findings

**1. MINOR, DEMONSTRATED (BASE, FROZEN, NEW). The lost records change what later ops do. The body says no op does otherwise.**
The body's table has "unions, cuts and intersections, both orders (6,008): all same, refusals included, 0 otherwise". Two cases of mine move. The scene is the row's 77 m³ slab with the 3 m² triangle standing on it.
- *For the better.* Slab built by ops, both grafted finished, so there are no findings. BASE leaves 16 records and the PR leaves 10. As the **tool of a subtract**, BASE refuses all seven non-empty cases tried with `ToolSeatUnread { record: 9, cells: [Vertex, Vertex] }`. The PR builds all seven. I checked two volumes by hand: 622.86375 and 17.84375.
- *For the worse.* Slab grafted as a bare solid, so its own nine touches are findings. Intersect with a box over `z` 0.5 to 1.5: BASE builds 40 m³ with 13 records and validates. FROZEN and NEW refuse with `ResultInvalid`, naming `VertexOnEdge` at the slab's own tips. On BASE the triangle's records stood in for the slab's: the row for (V29, E60) cites carried records 0 and 3, which are triangle–slab touches.
- I judge the refusal the honest answer. But the body denies the change, and the count's scenes evidently never use such an assembly as an operand.
- *Reproduce:* `review_lost_records_by_ops`, `review_the_op_that_moves`.

**2. MINOR, DEMONSTRATED (BASE, FROZEN). "No assembly was seen to reach this answer" is false of the wrong `Ok(true)` at a crossing.**
The body says it, and so does the row's new section on two sides that cross.
- Two prisms side by side over `z` 0 to 1, each notched to its own wall, share nothing. `finish_assembled` reports `SameSideInterference` of their tops on BASE and FROZEN.
- The row's own pair of slivers gives the same on FROZEN. I did not run that pair on BASE.
- The region door does not decide these pairs, and the faces' own reading does. So the wrong answer reached a public finding that two sound, disjoint solids interfere.
- *Reproduce:* `review_wrong_true_at_a_crossing_both_are_notched_to`, `review_delta_bow_public`.

**3. MINOR, DEMONSTRATED (all three), older than the PR. The same false interference is still named by another reader.**
- On NEW both scenes of finding 2 now report `TouchInterference { Edge, Edge }` at (0, 0, 0.5) in place of `SameSideInterference`.
- A bare slab with a wedge below its notch's tip, on the far side of its wall, gives it too: on BASE for the wedge over `z` 0.2 to 0.8, and on FROZEN also flush.
- It comes from `Blocked::Crossing` (`census.rs:16361`). By inspection, the solid's material about its upright tip edge is read without its other wall that holds that edge.
- On the row's slab, a wedge beside the tip reads rightly both bare and by ops, on FROZEN and NEW. I have no by-ops version of the notch scenes, so I cannot say whether recorded touches cure them.
- This is the row's defect one dimension up. It wants a row of its own. I found none by title.

**4. NOTE, DEMONSTRATED (BASE, FROZEN, NEW). A run is answered from its middle, and the middle can now be the odd point out.**
- `Declared::confine` (`census.rs:2120`) says that a run "lies in the closure wholly or not at all (the two cones are the same along it), so its middle answers for it".
- Set a spike's tip on the slab's edge at exactly the middle of its run with a block's edge, and the run's `Edge`–`Edge` record is not made. Move the block by 0.01 m and it is made.
- BASE does the same, since the tip is a vertex. By inspection the PR makes it so for two edges that touch, whatever their order. No op I ran built or refused otherwise for it.
- The premise is false by this PR's own definition of a cone. The sentence wants a *Not yet* and a row.

**5. NOTE, DEMONSTRATED (FROZEN). Three guards have no row that goes red.**
Green under 13 switches' worth of `census::tests`, `arc_interiors`, `lone_vertex_rows` and `contain::tests`:
- `cells_at` taking `End | Unread` as off the edge (`contain.rs:893`), which is the "refuses, never drops" half of claim 3 for a curved edge;
- `edge_bounds` reading an edge with the face on both sides as one half. My strut oracle gave 4 wrong `true` with it in 120 scenes, but FROZEN gives 4 on that seed too, at crossings, so I do not count it as caught;
- `in_one_cell`'s check that the placement holds the point.
`known` in `cells_of` is also green when removed: the position test alone finds the vertex in every row.

## The change that NEW adds (`PlanarProbe::Sides`, `census.rs:18986`)

I tried to make it wrong both ways, and it held.
- **Sharing pairs called apart: none.**
  - 368 pairs of strips crossing at angles from 1e-8 up, 1e-7 to 1 m wide, running 2e-8 to 1 m past the lozenge they share: 736 of 736 answers `true`.
  - 168 wedges whose tip stands 2e-8 to 1e-4 m past the other's side: 336 of 336 `true`.
- **Apart pairs called shared: none.**
  - Slivers from 1e-6 to 0.8 m, turned six ways, the cut 0 to 1e-3 m off the side. All 52 answers for disjoint pairs are `false` and all 188 for sharing pairs `true`. With the cut within the band, answers are `Undecided`, `false` or `true`, as they may be.
  - FROZEN answers `true` for every disjoint pair of that set that I printed.
- **Lattice oracle on NEW:** 1,312 scenes, no wrong answer, none unread.
- The same change as a switch on FROZEN clears every wrong `true` there, with the PR's rows green.
- The other source changes from FROZEN to NEW are gate markers and a type alias, as you were told.

## Claims

1. **`Ok(false)` is a certificate: held** (FROZEN, NEW). The oracle draws faces as sets of lattice triangles, so whether they share area is exact, under a random affine map, with holes, pinches, struts, and both facings.
   - My first two generators never made BASE answer a wrong `false`, so they proved little.
   - A third puts each corner of the shared triangle at a spike's tip on a straight side: **BASE is wrong in 96 of 600 answers, FROZEN in 0 of 2,400, NEW in 0 of 6,000**.
   - Seams were not drawn.
2. **`Ok(true)` is right too: falsified on FROZEN, held on NEW.** The suspicion was right. FROZEN gave 20 wrong answers in 787 scenes, and BASE 352 in 450 of the f64 scenes.
   - By argument, one notched face alone cannot cause it: both must be cut away up to the crossing.
3. **`cells_at` names every cell, and one in band refuses: held at `f64` and `Interval`.** The in-band refusal is pinned for a straight edge and not for a curved one (finding 5). Over a box it is settled only at half width 1e-12, 20 scenes; from 1e-10 the fixture body does not build.
4. **A crossing's word only for its two edges: held.** Taking it for every edge turns `a_third_edge_at_a_meeting_is_asked_how_it_runs` red.
5. **1 record where it left 7: held.** What is lost is three `VertexVertex` and three `VertexOnEdge`. Later ops do read them (finding 1). No validation verdict got worse on a body whose own touches are on record.
6. **No new reader from one cell: held for `face_cone`'s callers.** I searched what main added for placements, edge halves and face-of-edge reads. Beyond the lane's list:
   - `boolean/overlap.rs:809` and `:838` read a face's corners from the one cell named. By inspection it is safe there, since pieces are cut at every meeting and vertex of the other boundary first.
   - The solid's material about an edge (finding 3).
7. **`tangent_sectors` keeps its own gathering for a true reason: held.** On the by-ops slab, whose touches are ties, a wedge beside the tip and one inside the slab all read rightly. The doc covers only this one gathering; see Style 1.
8. **Cost: held for whole assemblies.**
   - One cone on a face of 1,000 corners went from 0.47 to 3.6 ms, about 8 times.
   - Two 200-corner gears stacked took 26.7 s against 25.7 s, and 100-corner 7.6 s against 7.1 s, on a shared machine.
   - A whole assembly with a face of 1,000 corners did not finish in my time limit on either tree.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for the functions around the change. The first two matter most.

1. **Q1, sure.** `contain::cells_at` (`contain.rs:839`) and `census::boundary_cells_at` (`census.rs:19975`) are two gatherings of one thing with nearly one name. Both take vertices first by distance, then edges with no end among them, and refuse in band. One is of a face and one of a solid, under different decision names and refusals. `cells_of`'s doc explains `tangent_sectors` and does not mention this one.
2. **Q4, sure.** `confine`'s "the two cones are the same along it" is a premise this PR removes (finding 4). Look for the class wherever one point answers for a stretch: the middles of a run's cells in `along_a_line`, and the curved run asked at one point of it.
3. **Q3, likely.** The strut case in `a_touch_reads_its_own_edges_and_a_seam_fills_both_sides` stays green when a strut is read as one half, so it does not show that a seam "fills both sides". It puts a partner on one side only.
4. **Q2, likely.** `// question-mark: not-a-search — every cell that holds the point is named` (`contain.rs:877`) and its like in `materials_meet` are written for a gate. The reason given says what the loop does, and not why the `?` may refuse for the whole query.
5. **Q7, likely.** `cells_at` takes `(at, known)`, a cell and a closure that restate one fact, and only for a vertex. The closure made no difference in any row or probe.
6. **Q7, unsure.** `in_one_cell` asks `cells_at` for each face, and where it says no, `face_cone` asks both again. The cells could be handed on.
7. **Q5, unsure.** The line in `cones_meet`'s doc that ends "An escalation is pushed where it leaves the question unread" runs well past its neighbours. It reads as pasted on.
8. **Q6, sure.** The body's "Not audited: the Boolean's readers" is disclosed with no row behind it. By Q6 it owes one, or a reason.

## What I executed

- **BASE, FROZEN and NEW:** the lattice oracle, the public-door scenes, and the later-op battery (8 tools, 3 ops, both orders).
- **FROZEN:** 13 switches in one binary. Red: a touch read by its two edges alone; a crossing's word for all; an edge asked beside its own end; an in-band edge dropped; only the first edge; the both-ways ends kept. Green: those of finding 5, `at` re-read instead of taken, and NEW's change.
- **FROZEN:** `cargo fmt --check` and `work.py lint`, clean.
- **NEW:** 572 of 572 of `census` (less `pierce_fuzz`), `ray_order`, `lone_vertex`, `contain::tests`.

**Not run:** any `sweep` test, so the sweep row is by the body's word alone; clippy, the gates, the doc gate; 1e-6 and 1.37e-12; `editor-core`; `pierce_fuzz`. Hosted CI skipped its test and lint jobs on both heads.

The branch had moved to `901ca141fc6` by the time I read the PR body. The body says the commits after NEW touch `work/` only; I did not check that.

## Deviations

- **The crossing of two sides, outside the brief's mend:** better than the brief.
- **The Boolean's readers not audited:** owes a follow-up (Style 8).
- **Silent: later ops that change** (finding 1). The body and row should say so.
