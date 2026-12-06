## For Ev

Unchanged except the following. The headline stands: no length in the certificate.

**New: how deep the conceded crossing can be.** You asked this on PR 8059 ("by how much? < eps?"). The numbers on main today, with K = 10:

| contact | depth bound today | proved by | proved where |
|---|---|---|---|
| edge end | 2.5·10⁻¹¹ m (ε ÷ 4K) | tier 3: angle × arm within ε, and sagitta past the band, at one arm | at tier 3's stations only; nothing between them |
| tied vertex | 2.5·10⁻¹¹ m (ε ÷ 4K) | the question's own two readings at the tie's arm | over the whole cell |
| lens node | ε | the pencil's residual, a distance decided within ε | over the whole cell |

- The shared edge's own certified error (at most ε) adds to each.
- Where main bounds the depth, it is under ε, as you were told.
- Between tier 3's stations along an end, nothing bounds it, today or after. That gap is already an open row (`a-wedge-end-is-legal-by-its-stations-not-certified-along-the-edge`).

**Changed recommendation, items 1 and 2: the certificate reads that depth as a distance.**
- The depth is (first-order rate)² ÷ (2 × relative curvature). It is a length by itself; no arm enters it.
- The certificate encloses it over the cell and requires it within ε. That is a concession of the same kind as the pencil's residual.
- **At a tie** it replaces the two readings at the tie's arm. I withdraw "the question finds the tie's two edges by name": on its own that left the depth at 2.5ε on tier 3's word, more than you were told.
- **At an end** it is new, and it closes the gap between stations.
- **At a lens node** nothing changes: the residual already does this.
- Result: at most ε at all three, proved over every cell, by one reading with one owner.

**Withdrawn sentence** (under item 1, "What it leaves possible"): "That is conceded today on tier 3's word, and stays so." True only at an end's stations.

**Alternative for the tie: tier 3 refuses a tie whose first-order angle is in the band.**
- It keeps the certificate free of any reading there.
- It bounds a depth with an angle × arm, the kind of stand-in the ruling removed.
- It refuses valid ties whose small angle opens the same way as the bend, which cross nowhere.
- It bounds the depth at the vertex only, not over the cell. I lean against it.

**Table in item 3, cusp row, replaced:**

| two normals are opposed (the cusp site) | names a refusal where tier 3 classed nothing | "the normals' sum is not decided nonzero", at the enclosure, no reach |

**Optional sentence, substance changed.** It must say two things: every rate the certificate reads is decided by its sign at its enclosure; and the band meets only distances the certificate concedes beside what the cells share. My round-1 sentence covered only the first, and only for the proof's scaffolding.

**Confidence.** The three numbers: sure for the tie and the lens, likely for the end (one helper unread). The depth as a distance, owned by the certificate: likely.

## For the orchestrator

**What moved me.** B's reading of `tied_vertex.rs` (item 1) and of `cusp` (item 4), both confirmed in the tree. A's first two clauses for the sentence of principle (item 6). My round-1 claim that tier 3's word holds the tie's depth under ε was wrong. My own argument (three roles: sign, distance, tier 3's fact) is not contradicted in either report.

**1. `level`: MOVE. B's account of tier 3 is the true one; none of the three final states was complete.**
- `tied_vertex::tied` returns true unless sine × arm is decided Positive. A pair with that product in the band is a tie, and `read_tie` keeps it once the sagitta at the arm decides. Tier 3 alone gives: slope × arm up to K·ε, sagitta past K·ε, so depth under K·ε/4 (2.5ε).
- `tied_parted`'s `level` is `is_zero(slope difference × arm)`, decided Zero, so within ε. With the sagitta past K·ε at the same arm, depth is under ε/(4K). That is the doc's number.
- A's "quarter band, guaranteed by tier 3's fact" is tier 3's number. Main's is ε/(4K), because `level` is at ε, not at the band.
- My key-matching covered the identity guard and not the depth.
- Final state: the depth, (slope difference)² ÷ (2 × least bend difference over the arm), decided Zero. It subsumes `level`: sides that are not tangent give a large depth. No key match is needed, and no arm.
- B's note "the tie change moves no body today" misreads `Facts::ties`: "produces none" refers to empty lists. `tied_side`'s doc names a census body that reaches a tied vertex.

**2. The numbers.** As in the table.
- End: `dihedral::wedge_of` maps `Sign::Zero` to `Smooth` and an in-band reading to an escalation (`WedgeVerdict::InBand`). `second_order_verdict` decides the sagitta at the same `folded_lever_arm` (`read_dihedral` and `tangent_second_order` both call it with the same reach). So at a station: rate × arm ≤ ε, κ·arm²/2 > K·ε, depth < ε/(4K).
- B's suspected defect (K·ε/4 at an end) is not there. A's unchecked point (two arms at an end) resolves to one arm.
- Lens: `pencil` decides `residual.over(q.whole()) / r` Zero at `SELF_INTERSECTION_PENCIL`; its ball uses `band.zero()`.
- No new defect to file. The open row should gain one line: the certificate proves no depth bound between stations.
- Unread: how `reach::decide_at_reach` decides Zero on a two-sided reach.

**3. Away from tier 3's stations: the proof is not complete without a bound of that kind. HOLD on the diagnosis, MOVE on recommending it.**
- `curving`'s doc takes the first-order rate as conceded on tier 3's End. Nothing in `end_parted` reads the rate over the cell. A strict sign of κ over the rectangle gives "strictly on κ's side past the zero" only beyond the first-order term, and that term is unbounded by anything in the cell. The sagitta at the run never bounded it either.
- At a tie the proof is complete today (slope at the vertex, bends enclosed over the arms) and stops being so if `level` goes with nothing in its place.
- At a lens it is complete: the pencil's identity is exact and R absorbs every other term.
- Owner: the certificate. It is the only reader that encloses over cells, and it already owns its other concessions (`on_vertex`, `side_on`, R).
- It decides something tier 3 never did. Tier 3's facts are the class and the parting at stations. The depth is a distance tier 3 does not read. A's objection ("decides a second time a fact tier 3 owns") does not hold of it.
- The row's witness (a pipe against an elbow's torus, κ changing sign between stations) is caught by the sign itself. The rate between stations is what nothing catches.

**4. Cusp: MOVE to B.**
- `first_order` calls `cusp` only under `classes.iter().all(|(_, class)| class.is_none())`, after every separator failed. An edge classed End returned earlier through `second_order_edge`. So it cannot read tier 3's class; it runs exactly where there is none.
- It returns `Outcome::Cusp`, which `clearance.rs` refuses at `CUSP_DEPTH` (10), naming the edge.
- It is not only a name. Levered at the cell ball's reach, a small cell reads any near-opposed normals Zero, so a thin crease on an unclassed edge can be refused at depth 10 where a deeper cell would certify.
- Final state: B's form.

**5. The refusal sentence: HOLD mine, with B's point added.**
- Today at an end: `end_exit` certifies on Parted, splits on Undecided unless stuck, and refuses at once only on Never or stuck. An in-band sagitta splits. The question never refuses "as ambiguous".
- Today at a lens: `pencil` returns `Unread` at once where the sagitta does not pass.
- After: a sign that does not resolve splits and refuses at the walk's stop, naming the contact. It refuses at once only where no smaller cell can help (no carrier, a stuck face, the lens). The depth reading behaves the same way.
- "Refuses as ambiguous" is tier 3's (in-band bend, in-band tie) and belongs in tier 3's sentence.
- Recourse: one story per decision, so the certificate's refusal carries tier 3's, the relative curvature's reciprocal.
- A's "keep the sentence" keeps a refusal the question cannot make without a scale. B's text says nothing of what the question does when the sign fails.

**6. The sentence of principle: owed. MOVE to A's first two clauses.**
- Substance: (a) every rate the certificate reads is decided by its sign at its enclosure; (b) the band meets only distances it concedes beside what the cells share.
- A's third clause is already ratified nearby ("decides none of it", "never re-deciding one over a cell"), and its "a cusp" is not true of the code.
- B's sentence is (a) alone. Without (b), the corner-vertex gap, the pencil's residual and the depth read as violations.

**For the measurement.** The mutant "tie read on signs" drops `level`, so it reads ties at tier 3's 2.5ε. Any body it newly certifies should be re-read with the depth distance in `level`'s place before it is counted.

Nothing was built or run.
