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
- What it leaves possible: a wrong-side tied line pair finishes (probed: no record, bar `Tier3`);
  so does an untied arc pair; every recorded wrong-side pair finishes as `Tier3Prime`.
- Tier 3's guarantee then depends on whether the two edges happen to share a vertex. That is an
  accident of topology, not a class of shape.
- The local battery reads material at the far ends of a run, which can be most of a circle away
  from the vertex. Tier 3′ then reads the same wedges again.
- The keel ships its coincident lips unrecorded. The finished-body contract says the op records
  them, "straight or curved alike".
- The ratified sentence has to change to say tier 3 reads some sides.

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
- **What it leaves possible:** an untied, unrecorded coincidence (the curved pinch, collinear lines
  sharing no vertex) still finishes unread, lines and arcs alike: the gate-search row
  (`the-gate-raises-no-unbacked-meeting…`) owes it.
- **Keel:**
  - Valid, and it finishes once `split` records its two lips. It decided they lie on one locus, and
    the README already says an op records such copies.
  - Until then it refuses typed (`UnrecordedContact`), where main refuses with `TiedVertexUnread`.
    That is a feasibility cost, not a reason to rank C lower.
- **Reversible:** easily; tier 3's scope is unchanged, and the hand-off folds into the gate's
  search when it lands, as does the Boolean's own `coincident_wedges_disjoint`.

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
- **What does a non-local reading at tier 3 cost?** A vertex verdict, taken at every finish and
  scalar and reused by tier 3′, comes to depend on geometry far from the vertex; census escalations
  surface as tier-3 refusals; the read runs twice where the census runs; and its three-point
  partiality is the census's, under tier 3's name.
- **Should the untied curved pinch be treated alike?** Yes, by the same rule: sides belong to the
  gate, over the body's meetings. But tier 3 has no tie to hand off, so the pinch is caught only
  when one of two things happens:
  - The void door reads the cells it grafted against the host and records the touch. DESIGN
    already asks this: "the cells a door made are read against the other pieces once, at that door".
  - The gate's search lands.

### Ratified text
- The tier-3′ sentence: unchanged under C. Under A or B it must change.
  It came in with Ev's merge of PR 4795 (per the brief; this checkout is too shallow to confirm),
  and states Ev's rule; under C the code catches up with it.
- These change with the code and decide nothing new:
  - The README's "where the code stands" paragraph. The gate reads the sides of every overlap it
    confirms, and refuses an unrecorded coincident tie.
  - The tied-vertex sentence in DESIGN `[topology.tiers]`. A coincident tie is not a tied vertex;
    it is a coincidence handed to tier 3′.
  - The `tied_vertex` module doc.

**Confidence:** C over A or B likely; "the gate reads no sides of records" sure (probe); "every
door finishes through the one gate" likely (traced for the Booleans and `split`); the keel
finishing under C once `split` records its lips likely, not probed.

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
- **Brief error.** "The doors that stop at tier 3 … read no band": `split` (and whatever finishes
  `insert_voids`'s output) runs the gate, which holds a band; the gap is that it reads no sides.
- **Not checked:** how `insert_voids`'s strict-inside evidence admits the curved pinch; whether
  `split` can record its lips cheaply (it carries the operand's records, mints none:
  `carried_across`). Under C the unit's keel test is red until it does; sequence that first (row
  `the-splits-at-rest-gate-reads-tier-3-where-a-finished-body-owes-tier-3-prime`).
- I did not read PR 8189's body or its review.

## Round 1

**Yes, my C contradicted ratified text, and I withdraw the shared-keys backing.**
- The sentence "the census … infers no record from shared bounds" came in with `a969fd87c0` on
  PR 5967 (`[ev] a finished body carries its contact records…`). That PR was opened and merged by
  `evgunter`.
- Its decision 3, "the census stops inferring an edge pair from shared bounds", was put to Ev in
  so many words, and Ev answered "the others also look good". It is ratified (sure).
- The same ruling set the order: the exemption retires only after the split, the Boolean's pinch
  and the Boolean's slit lanes emit records.
- So C, corrected: **a coincident tie is backed by a record and nothing else, lines and arcs
  alike.** Two shared point keys are a vertex fact, not an edge record.

**What C then does with today's straight slits on shared keys.**
- Final state: a tied line pair with no record refuses `UnrecordedContact { EdgeEdgeOverlap }` at
  the gate, as a tied arc pair does. That is no new rule. It is PR 5967's exemption retirement,
  reached through tier 3's hand-off instead of the census.
- C does not move that retirement earlier.
  - Until the exemption comes out, the gate takes a tied line pair on two shared keys as backed,
    as `ee_collinear_lane` does today, and reads its sides.
  - When the exemption retires, both readers drop it together. It lives in one predicate, so the
    census and the gate cannot disagree.
- Cost: B counts 51 tests with tied line pairs only on shared keys. Each turns red only where its
  producer still records nothing when the exemption retires.
  - The split's share goes when PR 7481 (`heldrecords/split-on`, open) lands. That PR records
    every coincident edge pair the split mints, straight or curved.
  - The rest wait on the Boolean's pinch and slit lanes, which PR 5967 already owes.
  - I have not split the 51 by producer, since B's probe logs no producer. Re-measure after
    PR 7481.

**Order.**
1. PR 7481: the split records its own coincident edges. The keel's lips arrive recorded, so the
   keel finishes under C with no further work. Before this, C would refuse the keel.
2. Confirming an edge–edge overlap record reads its sides, for lines and curves alike. This fixes
   the false `Tier3Prime` on its own, whatever else lands.
3. Tier 3 hands coincident ties to the gate. `settle` keeps one `Coincident` arm, and the arc arm
   requires a record from the start: no exemption ever covered curves.
4. The Boolean's pinch and slit lanes record. Then the exemption comes out of the one predicate,
   for the census and the gate at once. Re-measure at three ε.
5. Plan step 5, the gate's search, retires the hand-off and `coincident_wedges_disjoint`.

**B's report.**
- What moves me:
  - B's reading that `StraightPair` contradicts DESIGN `[topology.tiers]` item 3 ("legal only where
    the tangency is jet-determinate", PR 8059). That makes the coincident tie a rule correction,
    not just a placement. I adopt B's proposed DESIGN wording: a coincidence, not a tie, found by
    tier 3 and read by the gate.
  - B's "keep from the unit" list (`CoincidentArcs`, `wedges_overlap_at`, pass 5′ on recorded
    runs). I agree with it.
- Where we still differ:
  - Final state: nowhere material, once B also drops the shared-keys backing. B's report keeps it
    for lines ("today's reconstruction rule"), and that has the same contradiction as mine.
  - Wording: B adds a README sentence after the tier-3′ one. I would fold that into the
    finished-body paragraph, which is where the gate's contract lives, and leave the ratified
    sentence alone. This is a choice of text, not of design.
