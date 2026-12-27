# Review of PR 11871 at dd45fa431a1a6be3a64606f02e95a33d1646ee13 (merge base 463bb50878b)

**Verdict: APPROVE-WITH-FIXES.**
- Main loses nothing in anything I drove, and I found no document that certifies wrongly.
- Two of the PR's stated reasons are false, each shown at the reader. Both match your brief's definition of a MAJOR.
- I rate them as fixes, not a block: no document reached either. M1 is a refusal that main has too. In M2 the same body fails the final check.

## MAJOR by the brief's definition (neither reached through a document)

**M1. Beside a cone, a box and a member still leave different records with nothing open.** DEMONSTRATED at the wedge reader, sure.
- **Cause:** `FoldBinds` leaves nothing on the record, but where it is open the box goes on to read the cover. A cone's cover makes logged decisions of its own: `face_cover_in` calls `cone_hull_may_miss_apex`, which calls `Lift::decided` through `constraint`, and that is spliced where it answers. A member whose arm is shorter never reads the cover.
- **Probe** (`rv_fold_open_beside_a_cone_leaves_the_covers_verdicts`, `fixtures::cone_cap` against `cone_cap_in::<Interval>`, arm within ±1e-3 of the points' reach, zero coefficient):
  - the box answers Zero with 29 verdicts (`ChartClass::*`, `ChartIncidence::Cone`, `PcurveJointRead::Branch` and others) and no escalation;
  - a member whose arm is 1e-4 shorter answers Zero with 2 verdicts.
- A sphere cap records alike. By reading, only the cone arm logs verdicts of its own there.
- **It is not a regression:** main parts here as well, by `FoldBinds`. The result is a refusal, never a wrong certificate.
- **I could not reach it from a document.** Revolved cone–torus corners refuse as undecided on both builds, down to ±1e-8.
- **What to fix:** the closed row's "every reader of such a bound is cured with it", and the comment in `ReachBounds::above` ("the weighing leaves nothing there"). Cure the cone arm, or file a row.

**M2. "What the residual reads as held, the cover never reads as definitely off" is false for a windowed sphere or torus face, and at a cone's apex.** DEMONSTRATED, sure.
- **Cause:** a sphere or torus cover is met with a window read from the stored pcurves, not from the stored vertices. A point can be on the surface and outside that patch. `part_of`'s doc ("holds them by its construction") does not hold there.
- **Probe** (`rv_slid_symbolically`: a `Cover::patch`, and a point slid along the sphere past the window by s ∈ [0, 40ε], in a `Sym` session):
  - the box is held with nothing on the record;
  - the `f64` members at 20ε and 40ε read OFF, so they have no bound from above.
- **At `f64`** (`rv_slid_along_the_sphere`, a real sphere cap): a vertex 5ε to 12ε off its window is held in silence. At 20ε it is off.
- **Cone apex** (`rv_held_never_off`): points on the other nappe have residual 0 while the cover is more than Kε away.
- **Why no wrong certificate follows:** the vertex is also off its edge's end. `validate_geometric` refuses at `EndpointStart` from 2ε at `f64`, and escalates there over the box [0, 20ε].
- **What to fix:** the doc and the body's sentence. The code is saved by the final check, not by the reason given.

## MINOR

**m1. A mutant survives in `minted_face_cover`.** DEMONSTRATED, sure. With an open point let go in silence there, 745 of 745 `topo` rows pass (filter: reach, cover, describing, pcurves, edge_wedge, rim_wedge, contact, slit). No row in that set holds the PR's rule at the mint. I did not run all of `topo`.

**m2. No fast row guards `FoldBinds`'s silence.** DEMONSTRATED, sure.
- I left its verdict and escalation on the record in one mutant, and only the escalation in another.
- Both pass all 11 of `geom-brep`'s `reach_rows`. The first also passes the 745 `topo` rows; I did not get a `topo` result for the second.
- The k = 1.0 document catches both, and k = 0.9 catches neither. So one slow row holds half of the PR.

**m3. `TurnReach::of` reads the bound from above before anything needs it.** Count DEMONSTRATED, consequence BY-INSPECTION, likely.
- `pcurves/decision.rs`, `above: read.above_now()`. `singular_turn` takes the reach before its walk, and a definite turn uses only the bound from below.
- An open vertex now escalates on a joint whose answer never used that bound. My probe shows 2 escalations before anything is decided. Main dropped them.
- This is the brief's "re-raised on a reading that did not use the bound". No certified document hit it.

**m4. "I take this to be cancellation and scheduling" is wrong for two of the three `editor-core` rows.** DEMONSTRATED, sure for "does not move by itself".
- I counted brackets opened, not the author's own measure:

| row | runs | count |
|---|---|---|
| `a_seeded_pass_is_schedule_independent` | 43 | 16741 every time |
| `an_instances_copy_taken_over_with_a_lateral_face_held` | 43 | 32530 every time |
| `a_canceled_search_leaves_no_refusal_without_its_size` | 3 | 54463, 57287, 55470 |

- The missing frames in the first two are therefore deterministic. A frame that held only the two retired predicates would explain it (unsure); I did not instrument main.

## NOTE

- **n1.** A cone's residual can say OFF over a box while a member's slab distance says HELD, with nothing open. The body admits this. BY-INSPECTION, likely: my probe did not hit that combination, and it needs a vertex well off its cone.
- **n2.** `Undecided` carries escalations only. A candidate left `Unread` is not carried to later readers, though `rests_undecided` counts one. I found no path that produces one here. BY-INSPECTION, unsure.
- **n3.** The still-open ATTEMPTS row `a-ladder-that-answers-past-a-kept-rung-…` goes on listing both sites as "the answer's only trace". The correction is only in the closed BOXFINISH row. Sure.

## The claims

1. **On the record at the bound taken: holds**, except for the cover's own verdicts (M1). What stands in for the two verdicts at each caller of `above`:
   - `decide_past_a_zero`: the upper verdict, the straddle, or the gate rejection.
   - `contact::touch`: the one `ContactRead::Touch` answer.
   - `slit.rs`: `ClosedDisc`, or a typed `DiscSide` refusal.
   - `TurnReach`: `SingularTurn` or its straddle (m3).
   - `seam_face_reading`'s `turn_over`: falls back to the bound from below when it finds `None`, and never says so. I found no pair that this parts.
2. **The algebra holds for the whole covers.** 200,000 draws of wall, cone, sphere, torus and apex; K 2 and 10; ε 1e-12, 1e-9 and 1e-6; origins to 1e6. The only "held, yet off" cases were at the apex. At 1e6 and ε 1e-12 the uncharged residual reads OFF for points on the surface, which is past the 1e3 session box.
3. **The two ways in turn: holds** for vertices on their patch. Exceptions are M2 and n1.
4. **`Kept` holds.** An open point stands equally often on the first reading, a kept reach and a kept cover (two open points, two escalations each). `Farther` reads through it. `TurnReach` does not keep it across reads, but each joint reads again.
5. **Nothing lost, head against base:**

| document | main | head |
|---|---|---|
| corner k = 0.5, height ±1e-3 | `Parted` | certifies |
| corner k = 0.9, radius ±1e-3, 100 m out | `Parted` | certifies |
| corner k = 0.5, radius ±1e-6, 500 m out | certifies | certifies |
| sphere wedge, radius or angle ±1e-6 | certifies | certifies |
| sphere wedge, radius ±1e-7, 500 m out | certifies | certifies |

   - Corners at k = 1.0 and 1.0005 certify at the head; I did not run them on main.
   - Cone slices and cone–torus corners refuse the same on both.
   - An extruded elliptic wall and a revolved spheroid are not built yet, so those kinds are untested through documents.
6. **The rows can fail:** the author's two mutants each turn exactly one row red on this head. Mine survive (m1, m2).
7. **On today's main** (merged with 16df1621417): no conflict. The `topo` and `geom-brep` unit tests compile, 297 `topo` rows and 11 `reach_rows` pass. I did not compile `editor-core` there.

**My own search: 870 drawn wedges**, each a symbolic box against 8 `f64` members, the old rule against the new.

| | wall–plane | wall–wall | cone–plane | total |
|---|---|---|---|---|
| old rule, parted | 109 | 74 | 65 | 248 |
| new rule, parted | 0 | 0 | 0 | 0 |
| newly certified | 47 | 13 | 26 | 86 |
| newly open | 6 | 9 | 0 | 15 |

- The cone cover here is synthetic, so M1's verdicts are not in it.
- 12 of the 15 newly open draws were printed. Each has a vertex 1.4ε to 9ε off its wall, which is the intended refusal. The other 3 I did not see.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. The first two matter most.

- **Q3, sure.** `a_point_its_surfaces_residual_reads_held_is_never_off_the_cover` draws only whole spheres and tori, and cone points well off the apex. Its premise leaves out the patch and the apex, which are the two cases that fail (M2).
- **Q1, likely.** `part_of` asks the surface's kind a question about how the cover was built. `face_cover_in`, `minted_face_cover` and `part_of` are three matches over surface kinds that have to agree, with nothing holding them together. For one cylinder, one builds a wall and another a plain hull. M2 comes from this.
- **Q1, likely.** "Is this point on its face" still has several readers: `holds_points`, and the edge's endpoint checks among them. The new second reading brings `holds_points` close to check 2's question, on a different margin and charge.
- **Q2, sure.** `holds_points` has about 45 lines of doc and `part_of` about 33 for a ten-line match. The long argument in `part_of` is the one with the false sentence. A reader needs three facts: which kinds, what an open answer does, what the charge is.
- **Q2 / Q5, likely.** The comment on the arm in `ReachBounds::above` argues for longer than the code it sits over, and says nothing of the cover's own verdicts.
- **Q4, sure.** The describing row and the two wedge-reach rows that counted verdicts off the log now use the counter. The ATTEMPTS row went stale (n3).
- **Q7, likely.** `holds_asked` is a thread-local that production code calls under `cfg(test)`. The implementer discipline asks that a check not add a hook the code would not otherwise have. `POINTS_WALKED` is the precedent beside it, so this is one of a class.
- **Q7, sure.** `wedge_reach::Kept` has the same name as `geom_core::k_stats::Kept` (`Holds`/`Fails`), an unrelated type in the module it draws on.
- **Q3, unsure.** `a_vertex_that_may_stand_off_its_wall_stands_on_each_reading` asserts only that some escalation is there, so a double record would pass. I counted, and there is none today.

## What I ran, and what I only read

- **Ran:** the probes above, 7 mutants, head-against-base drives, the four rounded-corner rows (all pass), the trial merge.
- **Only read:** the caller table in claim 1, the spline seam path, the script gates. I ran no whole suite.
- **The builds were not pristine.** The head's test and driver builds carry my mutants, which act only when an environment variable is set, and, in the `editor-core` build, a frame counter.

**Where things are:** the probes are in `/home/user/rv-11871/crates/topo/src/rv11871_rows.rs`, the document driver in `/home/user/rv-11871/probe/rv11871/driver`, and the instrumentation in `/home/user/rv-11871/probe/rv11871/instrument.patch`. All of it is uncommitted; nothing was pushed or posted. I also made two worktrees, `/home/user/rv-11871-base` and `/home/user/rv-11871-merge`; I deleted their build outputs and left the worktrees.

---

# Decisions of the orchestrator (2026-12-27T13:09Z)

**Mergeable once M1 and M2 are cured.** Neither was reached by a document, and neither gives a wrong certificate today. But M2 is saved by another check and not by the reason given, and M1 is the very fault that the PR says is gone.

- **M1: TAKEN, cure the cone arm.** `cone_hull_may_miss_apex` answers `true` wherever anything stays undecided, and `true` only puts the apex into the hull. A `false` rests on verdicts that hold for every member of the box. So the hull holds the points of every member whichever way it comes out, and what was read to build it is the road and not an answer. It is read in `k_stats::step` with that reason, and leaves nothing.
  1. Say in the reason why either answer is sound for all members, and check that it is so for each of the readings under it: `Lift::decided`, the vertex at the apex, and the winding.
  2. Every other caller of the cover then loses those verdicts too. List the callers, and say for each that nothing it goes on to do rests on one of them. If one does, stop and write.
  3. The review's probe comes in as a row: the cone's cap with a short arm, whole records, a box against three members. Red before.
- **M2: TAKEN, in the code and not in the doc alone.** "The point is held" has to be true at every member, or stay open. Off a patch the residual says only that the point lies on the surface.
  1. Whether the residual may answer is a fact about the COVER THAT WAS BUILT, not about the kind of its surface (the review's first Q1 finding). The place that builds the cover says so: it holds all of the surface near these points, or it is a patch or a hull and the residual cannot speak for it. `part_of`'s match over kinds then goes.
  2. For a patch and for a cone's far nappe, the open cover reading stays as it is.
  3. First count what that costs: the documents that this PR gains, the four rounded corners, the 870 wedges, and editor-core's documents with a sphere or a torus. If a certificate of main's or a gain of this PR's goes, write to me with the number (at most 10 lines) before you choose anything else.
  4. The rows: the slid point on the sphere's patch, at `f64` and over the box, and a point past the apex.
- **m1, m2: TAKEN.** A row of topo's fast set for the open point at the mint, and one of geom-brep's for `FoldBinds` leaving neither a verdict nor an escalation. Each is seen red under the review's mutant.
- **m3: TAKEN.** The bound from above is asked where a decision uses it. If that cannot be done simply in `TurnReach`, say why in one line and file it as a P2 row.
- **m4: TAKEN.** The body says what is known: two of the three counts are fixed, and the cause is named or said to be unknown. One run of the counter on main settles it.
- **n1:** a line in the row that closes, no more. **n2:** nothing. **n3:** the ATTEMPTS row is corrected.
- **Style:** the premise of the first Q3 row takes in the patch and the apex (it belongs to M2). The docs of `holds_points` and of what is left of `part_of` shrink to the three facts that the review names. `wedge_reach::Kept` gets a name of its own. `holds_asked` may stay beside its precedent, but if a row can see the same on the record, take the hook out.

**Main has moved under this PR** (`geom::Cone`, `PairSide`): merge it first, so that the counts are taken on it once.

After the fix pass: rows at 1e-9, 1e-6 and 1.37e-12, gates and doc gate by name, hosted fast sets of geom-brep, topo, sweep and editor-core. The orchestrator reads the delta since dd45fa431a1, and the same reviewer agent runs its two probes and its 870 wedges on the new head.
