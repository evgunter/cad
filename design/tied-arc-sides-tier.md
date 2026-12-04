# Which tier reads the sides of two arcs of one curve tied at a vertex

## For Ev

**Recommendation (likely): neither tier. The finish gate reads the sides, and it does so for lines and arcs alike.**
- Tier 3 reads no sides. When its tie reading finds two edges that leave a vertex on one carrier
  (one line, or one circle), it keeps no fact and refuses nothing. It hands the pair to the gate
  as a meeting it found.
- The gate (`finish`, where every body becomes finished) does two things:
  - It refuses that pair if the body's records do not state it.
  - It reads the two material wedges of every edge–edge overlap it confirms.
- The ratified sentence ("Tier 3′ reads every touch for sides, the coincident edges on one piece
  included") stays as written. Today's gate falls short of it; this makes the gate meet it.

**Terms.**
- *Sides*: whether two coincident edges' material wedges are disjoint (D1). If they overlap, the
  pair is on the *wrong side*.
- *Coincident tie*: a tie that reads `HigherOrder` whose two carriers the one curve-pair reading
  reads as one curve.
- *Gate*: `AtRestBody::validate`, behind `finish`.
- *Record*: a contact record the body holds.

### Premise check (sure: by code reading and a probe)
1. **The finish gate reads no sides, even on recorded pairs.**
   - The gate runs tier 3, then `census::confirm_only` over the records. For an edge–edge record
     that only asks whether the two edges meet (`confirm_edge_edge`).
   - Probe: I took the unequal-bricks pinch grafted as a cavity (`a_doubled_line_does_not_revert`),
     recorded its touch, and handed it to `finish`. `validate_pseudomanifold` refuses it
     `CoincidentWedgesOverlap`. `finish` returns `Ok`, and its bar reads **`Tier3Prime`**. That
     happened at all 5 poses.
   - So the bar overstates what was checked. Every door finishes through this gate, so as far as
     sides go, every door "stops at tier 3", except a `⊔` (it runs the census) and the Boolean's
     own line read (`coincident_wedges_disjoint`).
2. **"The doors that stop at tier 3" are mostly not doors that finish bodies.**
   - `Body::revert` and `insert_voids` return construction state. Whatever finishes their output
     later is the gate.
   - `validate_geometric` is the tier-3 validator, and tier 3 promises nothing about sides.
   - `split` finishes through the same gate as everyone else.
3. **Where wrong-side pairs come from.**
   - Mainly from complementing a body that has coincident edges: `revert` does not re-pair sheets.
     The README says a door that complements material across such a locus re-pairs there. `∖`'s
     operand and the void door's cavity reach this.
   - Also from a join that pairs sheets wrongly, and from hand-built bodies.
4. **So the issue is evidence of a missing home.** D1's invariant (material sectors on one locus
   are disjoint) holds of every finished body, but nothing at the gate checks it. Each door adds its
   own patch: `∖`'s line read, `revert`'s structural refusals, and now tier 3's read of tied arcs.
   The real question is "what reads D1 at the gate". Which tier reads tied arcs is a symptom.

### The answers, as final states
**A. The unit (tier 3 reads a tied one-curve pair's sides; lines stay with tier 3′).**
- What it makes true: no finish ships a wrong-side tied arc pair, and the keel cavity finishes.
- What it leaves possible:
  - A wrong-side tied line pair finishes. My probe saw this with no record, bar `Tier3`.
  - A wrong-side untied arc pair finishes.
  - Every recorded wrong-side pair finishes as `Tier3Prime`.
- Tier 3's guarantee then depends on whether the two edges happen to share a vertex. That is an
  accident of topology, not a class of shape.
- The local battery reads material at the far ends of a run, which can be most of a circle away
  from the vertex. Tier 3′ then reads the same wedges again.
- The keel ships its coincident lips unrecorded. The finished-body contract says the op records
  them, "straight or curved alike".
- The ratified sentence has to change to say tier 3 reads some sides.
- It can be reversed, but every door that leans on it would need re-checking.

**B. A, extended to lines.**
- It is symmetric, and it closes the tied-line hole at every door.
- It keeps A's tie-keyed guarantee and A's reading away from the vertex.
- The sentence becomes "tier 3 reads the sides of coincident edges tied at a vertex, and tier 3′
  every other touch". The split rests on topology, not meaning.

**C. The gate owns sides; tier 3 owns only "is this a coincidence" (recommended).**
- **Tier 3:**
  - A `HigherOrder` tie on one carrier is a coincident tie. For lines that is the shared ray; for
    arcs, the unit's one-curve test (`census::curved_overlap`, built on `curve_pair::meet`).
  - A coincident tie is neither a fact nor a refusal. It goes out in tier 3's verdict as a meeting
    found.
  - Two curves that agree to high order still refuse `HigherOrder`.
  - Tier 3 reads carriers only. It never reads material away from the vertex.
- **Gate:**
  - If no record states a coincident tie's pair, the gate refuses
    `UnrecordedContact { EdgeEdgeOverlap }`, the census's own finding. A pair is recorded either
    in the body's records or structurally (both bounds shared).
  - For every confirmed or structural edge–edge overlap, the gate reads sides with the readings
    passes 5 and 5′ already use (`ee_overlap_sides`, `curved_overlap_sides`).
- **What it makes true:** at every finish, no wrong-side pair among the recorded or tied
  coincidences, lines and arcs alike. The bar's `Tier3Prime` becomes true.
- **What it leaves possible:**
  - An untied, unrecorded coincidence (the curved pinch, or collinear lines that share no vertex)
    still finishes unread, lines and arcs alike.
  - That stays the open row for the gate's search for unrecorded meetings
    (`the-gate-raises-no-unbacked-meeting…`).
- **Keel:**
  - Valid, and it finishes once `split` records its two lips. It decided they lie on one locus, and
    the README already says an op records such copies.
  - Until then it refuses typed (`UnrecordedContact`), where main refuses with `TiedVertexUnread`.
    That is a feasibility cost, not a reason to rank C lower.
- **Reversibility:** easy. Tier 3's scope does not change. When the search lands, the hand-off is
  just the search's tied case and can be folded into it.
- The Boolean's `coincident_wedges_disjoint` then reads only the Boolean's own unrecorded line
  pairs, which is a narrow search. It can be deleted when the gate's search lands.

### The questions asked
- **Should lines and arcs split between the tiers the same way?** Yes (sure). Whether two wedges on
  one carrier overlap is the same question for a line and a circle. A and B differ only in where
  they draw the line, and A's asymmetry has no basis.
- **Does a door that stops at tier 3 owe anything about sides?**
  - No (likely). Tier 3 is a validator's tier, and promises nothing about sides.
  - What owes sides is the finished body, and every door pays for that at the one gate.
  - `revert`'s `CoincidentEdges` and `CoincidentArcs` stay as early refusals in place of the
    missing re-pairing. The unit's `CoincidentArcs` is right and symmetric. Under C no guarantee
    rests on them.
- **What does a non-local reading at tier 3 cost?**
  - Tier 3 runs at every finish, at every scalar, and tier 3′ reuses its facts unchanged. A vertex
    verdict would then depend on geometry far from the vertex.
  - It couples the local battery to the census's lanes: an escalation in the census would surface
    as a tier-3 refusal.
  - Where the census runs, the read happens twice.
  - It reads three points of the run and not between them, so its guarantee is partial in the same
    way the census's is, but under tier 3's name.
- **Should the untied curved pinch be treated alike?** Yes, by the same rule: sides belong to the
  gate, over the body's meetings. But tier 3 has no tie to hand off, so the pinch is caught only
  when one of two things happens:
  - The void door reads the cells it grafted against the host and records the touch. DESIGN
    already asks this: "the cells a door made are read against the other pieces once, at that door".
  - The gate's search lands.

### Ratified text
- The tier-3′ sentence: unchanged under C. Under A or B it must change.
  - It is said to have come in with Ev's merge of PR 4795; this checkout's history is too shallow
    to confirm that.
  - It states Ev's rule. Under C the code catches up with it.
- These change with the code and decide nothing new:
  - The README's "where the code stands" paragraph. The gate reads the sides of every overlap it
    confirms, and refuses an unrecorded coincident tie.
  - The tied-vertex sentence in DESIGN `[topology.tiers]`. A coincident tie is not a tied vertex;
    it is a coincidence handed to tier 3′.
  - The `tied_vertex` module doc.

**Confidence:**
- C over A or B: likely.
- "The gate reads no sides of records": sure (probe).
- "Every door finishes through the one gate": likely (traced for `∖`/`∪`/`∩` and `split`, not
  every door).
- The keel finishing under C once `split` records its lips: likely, not probed.

## For the orchestrator
- **Probes**, on this branch in `crates/topo/tests/a_doubled_line_does_not_revert.rs`, at all 5
  poses:
  - `probe_finish_gate_on_the_recorded_unequal_pinch`: census `CoincidentWedgesOverlap`, while
    `finish` gives `Ok(Tier3Prime)`.
  - `probe_finish_gate_reads_no_sides_of_a_recorded_pair` (the line slit grafted reversed): census
    `CoincidentWedgesOverlap` with no record needed (both bounds shared), while `finish` gives
    `Ok(Tier3)`.
- **Defect to file, off the question** (`work/heldrecords/`, P1). `Bar::Tier3Prime` is claimed for
  a body whose recorded overlap has overlapping wedges. `confirm_only` → `confirm_edge_edge`
  confirms the meeting and never reads sides. Witness: the probe above. I did not file it, because
  this branch is never merged.
- **Brief error.** "The doors that stop at tier 3 … read no band" does not match the code:
  - `revert`'s refusals are structural, but `insert_voids` and `split` finish through the gate,
    which does hold a band.
  - The real gap is that the gate does not read sides at all (premise 1).
- **Not checked:**
  - How `insert_voids`'s strict-inside evidence admits the curved pinch.
  - Whether `split` can record its keel lips cheaply. Its gate carries the operand's records and
    mints none of its own (`splitting/mod.rs`, `carried_across`).
  - Under C, the unit's keel test goes red until `split` records its lips. Sequence the split's
    recording first (row `the-splits-at-rest-gate-reads-tier-3-where-a-finished-body-owes-tier-3-prime`).
- I did not read PR 8189's body or its review.
