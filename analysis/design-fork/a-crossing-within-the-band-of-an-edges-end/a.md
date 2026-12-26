# Report: a crossing near an edge's end, where the end is within ε of the other edge

## Recommendation

**The end owns the meeting. The census should read a touch of vertex V on edge E, and no crossing. The operation should record exactly that, (V, E), as it already does. The edge–edge half of this landed on main on 2026-12-25 (PR 11045). What still stops the witness is the same mistake in the census's edge–face pass (pass 4), and the fix belongs there: `crates/topo/src/census.rs`, `EfPair::on_signs` / `pierce_inside`.** (sure)

The rule: where one cell's boundary touches the other within ε, and a crossing's place is joined to that touch by a run that stays within ε of the other cell, the two are one meeting, and it stands at the touch. The crossing's own place is an offset divided by a sine, and decides nothing.

- **The orchestrator can settle it. It is not a question for Ev** (likely). `crates/geom-brep/README.md` C5 already states the rule for two curves ("a stretch with one meeting is that meeting") and for a curve and a face ("A crossing's side of a face's boundary is asked of the span … the two are one meeting, and it stands at that point"). The census's pass 4 does not follow it. No ratified text has to change.
- One limit on applying it is a choice to log: a crossing decided more than Kε inside the face stays a pierce (below).

## Corrections to the premise (measured on `origin/main` 7c132f4e11, ε = 1e-6)

1. **Pass 5 no longer stops here.** `span_reading` and `pm_census_ee_span` are gone from that path. An end within ε of the other line now answers "no crossing" in both readers: the chain (`crossing_run`) and the curve-pair table (`joined_to_ends`). `segment_fuzz::a_t_contact_at_a_small_angle_is_no_crossing` holds a pair of this class.
2. **`w345 a3.8` ships no `EdgeEdgeCross` any more.** `SHIPS_A_FINDING` is stale ("0 findings, pinned 1"). The body now has one finding, `BoundaryCrossesItselfUndecided`, `PieceInBand`, at V. The test files that under its accepted `UNREAD` class.
3. **`w60 a4` is still undecided, for a new reason, in both unions:**
   - `CensusEscalated { Edge E, Face F, ContainRead::Vertex, margin 2.0405e-6 }`, where F is the prism's top face;
   - and the solid pair's `CensusUndecidable` / `MayOverlap`, which follows from it.
4. So `near_tangent_pierce_poses_build_…` is red on main at 1e-6 now, because both its pins are out of date.

## What it is evidence of

Pass 4 asks one thing: does E pass through the *inside* of F? `pierce_span` places the point q where E's line meets F's plane. That is V's height off E divided by the sine, so 2.04e-6 from V. `pierce_inside` then asks `contain` *which cell* of F holds q. That door tests vertices first, reads q in band of V, and refuses.

- **The question asked is finer than the one needed.** Whether q is on V or on the edge T beside it cannot change "not inside". [verdicts] forbids this: "An instrument represents no tie-break the band forbids it to make."
- **q is the wrong thing to ask about.** Here V is 2e-7 below or above E, a sign inside ε that may not be read. With one sign q lies on T. With the other it lies on T's extension, outside F, 2.04e-6 from V. Both signs refuse today.

This sign argument also settles the record. If the operation owed an edge–edge record when V is 2e-7 on one side, and none on the other, a sign inside ε would decide what is owed. So no (T, E) record can be right while V is on E.

## The final state

- **Census, two edges:** as on main. End within ε of the other edge: the end's touch. Every end past Kε and the lines within ε: a crossing, owed an edge–edge record. End in between: undecided, on the end's own distance, never on the crossing's place.
- **Census, edge and face (the change).** With E's ends decided on opposite sides of F's plane:
  1. q decided more than Kε inside F: a pierce, as today.
  2. Otherwise, if E meets F's boundary (a corner on E, or a boundary edge crossing E) and E stays within ε of F's plane from there to q: no pierce. That touch belongs to the vertex–edge or edge–edge pass, which wants its record and has its sides read.
  3. Otherwise as today, refusals included.
  - For a straight edge and a plane, the run in step 2 needs no walk. Height is linear, zero at q, and at most ε at the touch, so the run is within ε throughout.
- **Operation:** no change. The union already records (V, E).
- **Sides** are read at V. That is where a real overlap would show, and a record licenses no side (C2).

**Worked example (`w60 a4`).** Today: three correct records, right volume, body undecided. After: V on E is confirmed from its record, E passes through F nowhere, the sides at V read as rest, and there are no findings.

## Evidence from a prototype (thrown away; diff kept at `prototype.diff` beside this report)

- With the boundary touch taking the crossing, all eight `w60 a4` unions pass tier 3′ with **zero findings**: tilts ±1e-7 and ±3e-7, both operand orders. These cover both signs of V's offset. In the full pose test, the stale `w345` pin was then the only wrong run.
- **Step 1 is needed.** The prototype let the touch take *every* crossing, decided-inside ones too. That broke 5 of 579 `census::` unit tests, all in `pierce_fuzz`: real pierces 1e-4 m inside a face were read as nothing. Unmodified main passes all 579.
- **Not run:** the recommended version with step 1. It differs from the prototype only by keeping today's answer for decided-inside crossings, and the failures I read in all five tests were decided pierces answered as nothing (I read the first few of each, not all).

## The alternatives

| Final state | Why it loses |
|---|---|
| **A. Boundary touch owns the crossing, in pass 4 (recommended)** | |
| B. Ask only "is q on the boundary, whichever cell?" | Smaller, and it follows from the same clause. It fixes the sign that puts q on T and still refuses the mirror pose, so a sign inside ε decides the outcome. |
| C. The touch owns every crossing, decided-inside ones too | The most literal reading of C5, and symmetric. It drops a definite interpenetration finding and leaves it to the sides read at the touch. The unit tests above show real loss. |
| D. The operation records (T, E) as well | Records one meeting twice, and only for one sign. A record names cells whose *interiors* meet ([topology.records]); here the meeting is at T's end. |
| E. The operation moves V or splits E there | A union keeps the operands' geometry; [verdicts.closeness] glues cells "as they stand". It would alter a body whose volume and records are right to suit a reader. |
| F. Leave it undecided, and accept that in the test | Honest only if the geometry were ambiguous. It is not: V is decided on E, and every reading of q gives one answer. |

A is easy to reverse: it is local to one pass.

**Longer term** (likely; a tracker row, not a blocker). Pass 4 is a private copy of a question the boolean already asks by the C5 rule (`boolean/face_reading.rs`, `Beside` / `on_the_run`). [one-way.readings] says there should be one reader. Pass 5 made that move for lines on different planes (PR 10658). If pass 4 follows, step 1 must be reconciled with C5's text. The boolean asks where to cut, so the boundary point is right for it. The census asks whether material interpenetrates.

## Ratified text

- Nothing to change for the fix. The checkout is shallow, so I could not trace who wrote the C5 sentences or whether Ev approved them in their own words. Check that before leaning on them as ratified; the argument from [verdicts] stands without them.
- **A possible wording gap, not blocking.** [topology.census] lists "a vertex, a point key or an edge" as what two cells can share, and otherwise reads their *least* distance. T and E share only a *recorded* touch, so read literally their least distance is zero and a record is owed for the pair. [topology.tiers] counts recorded contacts among a body's ties. Naming ties in both clauses would remove the mismatch. That edits DESIGN.md, so it goes to Ev if anyone wants it.

## For the orchestrator

1. **Rewrite the row**: its mechanism is out of date from "The finding that left the boundaries unchecked" on. The fix is in the census, so agree the seam with CENSUSREAD.
2. **Tests the fix owes:**
   - `w60 a4` at both tilt signs, both orders, clean at 1e-6;
   - an edge crossing a *boundary edge* of a face at a shallow slope, q in band (the prototype had code for this, but none of the poses I traced used it);
   - an edge that enters the face's *interior* past a touched corner with q in band, showing that the sides at the corner report the overlap. **I did not test this, and step 2's safety rests on it** (likely);
   - the existing `pierce_fuzz` rows, unchanged.
3. **Take out both pins.** `SHIPS_A_FINDING`'s one entry goes, and `w345 a3.8` joins the `UNREAD` runs. The count pinned for 1e-6 is 2; I did not measure the new one.
4. **`w345`'s `PieceInBand` is a different defect**, probably `work/censusread/a-planar-piece-in-band-refuses-a-self-touch-its-sectors-read.md`, which names a sibling pose. My reading of the cause (a far vertex of the top face, 1.02e-5 off the line of the edge through V) is unsure. This fix does not touch it.
5. `work/censusread/the-census-pierce-refuses-a-grazing-edge-within-its-placement-span-of-the-boundary.md` is the same place in the code at `Interval`. Step 2 should clear some of its refusals (unsure, not measured).

## Confidence

- Sure: the premise corrections; the end owns the meeting; pass 4 is the remaining stop; B misses the mirror pose.
- Likely: step 2 hides no overlap; no question for Ev.

## Disclosures

- I did not read the row's "The options". A search of `work/splitdoor/log.md` showed me one line saying that four options exist, that one widens what the test accepts, and that one conflicts with the `w345` pin. I saw nothing else of them, and no other designer's report.
- My worktree and its target directory are removed. Nothing in `/home/user/cad` was changed by me. I used a build beyond the first because the prototype's result decides between A, B and C.
