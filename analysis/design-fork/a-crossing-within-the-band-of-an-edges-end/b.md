# Report: an edge crossing beside an end that lies on the other edge

## Recommendation
**Read the crossing as V's touch, wherever it is asked. The op owes only the record it already writes, `(V, E)`. The fix belongs in the census, in pass 4 (edge × face).** Pass 4 should cut the edge where it meets the face's boundary, and read each piece by the heights of its two ends. Today it places one point, `q`, and asks which boundary cell holds it. (Likely.)

**Not a question for Ev; the orchestrator can settle it (sure).** Ev has approved the rule, C5 in `crates/geom-brep/README.md`:
- "A crossing's side of a face's boundary is asked of the span": where the span stays on the surface from the crossing to a point where it meets the boundary, "the two are one meeting, and it stands at that point".
- PR 7887 (Ev, 2026-11-30, "sounds good!"): one end rule for every lane.
- PR 10433 (Ev, 2026-12-24, "sounds good!"): where the span passes over the face's boundary on such a run it meets it there, whichever way it enters.
The boolean follows this rule. The census's straight edge × face lane never adopted it. No ratified text changes.

Disclosure: **I saw the row's options list.** The brief says to stop at the heading "The options", but it is a bold line, not a heading, so my cut-off missed it. I read it before doing any design work. Its option 2 is close to my rule for two edges; that part had already landed (below). The list does not mention the edge × face finding.

## Premise check: the row is stale (sure; measured on main `a9d6ccf026`, ε = 1e-6)
1. **Edge against edge is already settled.** PR 11045 (merged 2026-12-25, after the row's last measurement) made both edge-pair readers give the crossing to the end:
   - `crossing_run` in `census.rs`, for two edges on one plane record;
   - `curve_pair::meet` through `run_on_curve`, for edges on different records, as I read `lines_meeting` for this pair.
   Neither uses offset/sin(angle) any more to decide whether the edges cross.
2. **w345 a3.8 no longer ships the `EdgeEdgeCross`.** Its pin fails with "the pinned findings moved (0 findings, pinned 1)". What is left on that body is one `BoundaryCrossesItselfUndecided`, `PieceInBand`, at V. The test counts that kind separately (`UNREAD`).
3. **w60 a4 still stops, but on another pair**: E against the prism's **top face**, not its top edge. Both unions give:
   - `CensusEscalated { Edge(25v1), Face(1v1) }`, predicate `ContainRead::Vertex`, margin 2.04046e-6 (`Edge(13v1)`, `Face(7v1)` in the other order);
   - then `CensusUndecidable { Solid, Solid, MayOverlap }`, "another finding left their boundaries unchecked", which follows from it.
   So the pin's `ThinInBand` text is out of date, and the pinned test should be red at 1e-6 on main now. I inferred that from the unpinned run.
4. The records are as the row says: `(V, E)`, one vertex–face, one edge–face.

**Mechanism.** `EfPair::on_signs` sees E's ends on opposite sides of the plane z = 1. `pierce_span` places the crossing at `q`, 2.04e-6 along E from V. `pierce_inside` asks containment about `q`. Containment must name the cell that holds a point, so it asks "is `q` at V?" first, and refuses in band. But `q` is on the prism's top edge to within rounding, and the pierce only needs to know whether `q` is inside.

## What this is evidence of
Pass 4 has two lanes for one question. If both ends of the edge are on the plane, it cuts the edge at the face's boundary and reads the pieces (`ef_cuts`, `ef_overlap_cells`). If the ends are on opposite sides, it reads one point and asks nothing about the boundary the edge passes on the way. The second lane is the flaw.

## Why "V's touch" is right
Let δ be V's signed offset from E, |δ| ≤ ε, and θ the angle between the edges.
- δ = 0: V is on E, the lines meet at V, and only `(V, E)` is owed. This is a plain T contact.
- δ = +2e-7: the lines cross δ/sin θ along.
- δ = −2e-7: they do not cross inside the edges at all.
All three read Zero. A reading that reports a crossing for one of them takes the *sign* of a length inside the band, which `[verdicts]` forbids. Between V and the crossing the edge stays within ε of the other line, because distance from a line is convex. So there is one stretch and one meeting, and V holds it. The same holds for E and the face: E is within ε of the plane from V's foot to `q`, since its height there is linear.

**It hides no overlap (likely).** A record excuses no side (topo README, C2: "A record licenses a coincidence, and never a side"). If E really dives into the material past the crossing, V's touch reads the directions there, where the angle is definite, and refuses. I argued this from the text and did not test it with an interpenetrating body.

## The design
For edge E and planar face F, E not bounding F:
1. Cut E at its ends and at each meeting with F's boundary (`ef_cuts`, which already reads through the shared meeting readers).
2. Read E's height off F's plane at each cut.
3. Read each piece between consecutive cuts by its two end heights:
   - *opposite sides*: a crossing clear of all the boundary; a pierce if `q` is inside F;
   - *one end on the plane*: nothing here; that cell's own pass holds the touch;
   - *both on the plane*: the piece lies in the plane; today's overlap lane reads it, with its bounds backed by their records;
   - *one side*: clear.
4. An undecided cut or height refuses, naming itself.

The overlap lane and the pierce lane become one. V as an end of E, and V as a corner of F, get one treatment.

| V's distance from E | Read as |
|---|---|
| ≤ ε | V's touch, `(V, E)` owed. The crossing is not a second meeting, however far along. |
| ε to Kε | Undecided, on V's own distance, which moving the geometry changes. Not on the crossing's place. |
| > Kε | V is clear. A crossing inside both edges is real, and owes its own record. |

**Prototype.** I built steps 1–3 behind a switch, for the opposite-sides case only, reading a both-on-plane piece as clear rather than sending it to the overlap lane (`prototype.patch`, private directory; not for landing). E against the top face reads `[Negative, Zero, Positive]`. **Both w60 unions then pass tier 3′ with no finding at all.** The only failure left in that run is w345's outdated pin.

*Not run*, because I was asked to free the disk: the full pose list with the prototype (it ran only on w60 a4 and w345 a3.8, both tilts), and topo's census rows. Of those, `pierce_rows`, `pierce_fuzz` and `pierce_tilted` are the most likely to move.

## Alternatives
- **A. Ask containment only "inside or not".** `q` within ε of any boundary cell is not inside, whichever cell it is. Small, and by the coordinates it clears w60 (not run). It loses because it still judges a point: with V on E and E dipping into F at a shallow angle, `q` can lie many ε inside F and be reported as a pierce beside a valid `(V, E)` record, and again only for one sign of δ. It is a sound first step if the full change is held up.
- **B. The op also records edge–edge, or edge–face.** It would record one touch twice, and for one sign of δ only. The census now gives the crossing to V, so it should find such a record stale. An op records a decision it made, and it made one: V on E.
- **C. Keep refusing.** Honest about `q`'s place, but nothing depends on that place. It refuses a body whose every contact is decided and recorded.
- **D. Have the boolean move V onto E.** Contradicts `[topology.conventions]`, "No snapping".
- **E. Let the test accept the refusal.** Changes no kernel behaviour, and a user's body still fails the gate.

The recommended state is easy to reverse: one function's lanes, no stored data, no new record kind.

## What to do
1. Rewrite the row: retitle it to the edge × face reading, and replace its cause and options.
2. In one PR: the pass 4 change; remove the `pinned_red` wrapper; empty `SHIPS_A_FINDING` with its FUSE paragraph. Check `unreads()` at 1e-6 (pinned at 2), since w345 a3.8 may now add to it; the test stops before that assertion today.
3. Rows to add: V at +δ, 0 and −δ off E giving one answer; an edge that dips into a face past a corner on it, once legal and once interpenetrating; V at 3ε, refusing on V's distance.
4. It is census code, so CENSUSREAD may be the better owner than SPLITDOOR.
5. Optional wording: C5 states the end rule under "A curve and a face", but the code applies it to two curves too. A sentence under "Two curves" would describe what PR 7887 decided.

## Beside the question
- **The middle row of the table is not met for two edges on different plane records.** `curve_pair::meet` answers a definite crossing beside an end in the gap, and the census drops the refusal. Filed: `work/restfront/the-census-drops-what-a-curved-pair-could-not-read-past-a-found-meeting.md` (P2). PR 11045 may have fixed the "validates clean" pose there; I did not re-measure it.
- **An edge resting across a narrow face, tilted so that its far ends leave the band.** By the code, pass 4 would call it a pierce, and the design reads it as an overlap. No union I tried reaches it: a cube's edge across a 0.04-wide post, tilts ±2.5e-5 and 2e-4, refuses in the boolean in both orders. Tilts 0 and 1e-6 build and pass. So it is reachable only by a body with records from elsewhere.
- Whether the census's *curved* edge × face reading has the same gap: not checked.

## Confidence
Sure: the premise corrections, the mechanism, that the rule is ratified. Likely: the full design over A, and that no overlap is hidden. Unsure: how many census rows move.
My worktree and target directory are removed, and my two queued builds were stopped before they started. The checkout is unchanged.
