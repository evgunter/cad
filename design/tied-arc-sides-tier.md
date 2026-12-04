# Which tier reads the sides of two arcs of one curve tied at a vertex

## For Ev

**Recommendation (likely): tier 3 finds the coincidence; the at-rest gate reads its sides. Lines
and arcs are treated alike.**
- Where two edges leave a vertex along one carrier, tier 3 reads a **coincidence**: one line, or
  one curve by the census's one-curve reading. It is not a tie, so tier 3 keeps no fact of it,
  refuses nothing for it and reads no sides.
- Tier 3 passes it on to the gate. Every door's at-rest gate (`finish`) reads each such pair for
  sides with the census's one wedge test, as it reads each of the body's contact records.
- The gate also refuses a found coincidence no record backs, lines and arcs alike (your PR 5967:
  the census "infers no record from shared bounds"). Until the ops that build straight slits record
  them, the interim shared-bounds exemption lets those pass, sides read.
- Two arcs on two curves that tie past second order still refuse `HigherOrder`.

Terms: a **tie** is two edges leaving a vertex along one ray. The **gate** is `finish`: tier 3
plus confirmation of the body's records. The **census** is tier 3′'s global reading of touches.

### Premise check (sure)
- **No door stops at tier 3 by design.** Every door that returns a finished body pays one gate:
  `finish`, which is tier 3 plus confirmation of the records the door hands it.
  - That confirmation (`census::confirm_only` → `confirm_edge_edge`) checks that a recorded pair
    meets. It reads **no sides**, for lines or for curves.
  - Sides are read in two places only:
    - the Boolean's extra line-only sweep (`coincident_wedges_disjoint`);
    - the full census, which runs at `⊔` (`finish_assembled`) and wherever a caller asks for
      `validate_pseudomanifold`.
  - So what stops wrong sides is whether a gate reads sides at all: today only the Boolean's,
    for lines.
- **`Body::revert` and the void door are not gates.** They return construction state, read by
  the finish of whoever uses it.
- **The straight-pair pass contradicts ratified text.**
  - DESIGN `[topology.tiers]` item 3, ratified on PR 8059, makes a tied vertex legal "only where
    the tangency is jet-determinate".
  - Two lines along one ray are not. `settle` passes them silently (`StraightPair`), an
    agent-written exception never put to you; the unit adds a second (`OneCurve`).
- **The issue points at a reading with no owner.** README's tier-3 paragraph promises D1 (material
  sectors on one line disjoint) and assigns tier 3′ to read it; only the Boolean (lines) and `⊔`
  do. Tier 3's tie reading already *finds* coincident edges at every gate, locally; nothing acts
  on it.

### Ratified text this changes
- **README, the sentence near line 829** (PR 4795, approved by you). Keep it as it is and add one
  sentence after it: "Tier 3 finds the coincident edges that leave a vertex along one carrier and
  keeps no fact of them. Every at-rest gate reads each it finds for sides, as it reads each of its
  records, and refuses one no record backs." (Or leave the sentence alone and say this in the
  "where the code stands" paragraph: the sentence already decides it; see Round 1.)
  It extends side reading to the gate and retires nothing the sentence decides.
- **DESIGN item 3, after "and so is a tied vertex"**, add: "Two edges along one carrier there are a
  coincidence, not a tie: tier 3 finds them and the gate reads them as tier 3′ does."
- **The finished-body paragraph** ("tier 3′ over its records"): the gate's bar covers its records
  *and* the coincidences tier 3 found. Confirming a recorded overlap now reads its sides too. A
  record answers for the run, never for its sides, which is the unit's own wording in pass 5′.

### The answers, as final states
**C — recommended: tier 3 finds, the gate reads, lines and arcs alike.**
- True: every finished body has every coincidence its gate knows of (its records, every tied
  one) read for sides. A wrong-side tied pair, line or arc, is never certified. A value-decided
  coincidence ships recorded, as `[coincidence]` requires, never as a silent pass.
- The keel finishes once the split records its slit's two arcs. README already owes that ("the op
  records them, straight or curved alike";
  `work/heldrecords/a-curved-slit-fails-tier-3-prime-on-its-two-coincident-arcs.md`, P1,
  dispatched). The record's confirmation then reads the right side as disjoint and passes.
- Straight slits pass unrecorded on shared bounds only while PR 5967's interim exemption stands;
  their sides are read meanwhile, and they need a record once it retires.
- Left open: an untied coincidence nothing records (the untied pinch; an untied line overlap
  outside a Boolean), exactly plan step 5
  (`the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build`), filed.
- Code: tier 3 uses the one-curve reading only to classify; the unit's one wedge test
  (`wedges_overlap_at`) moves to the gate's confirmation; `settle` keeps one `Coincident` arm.
  Stricter than the others, so easy to relax later.

**A — the unit: tier 3 reads the sides of a tied one-curve pair itself; lines stay as today.**
- Pros: lands now; the keel finishes now with no record; every gate stops a wrong-side tied arc.
- Cons:
  - Opposite rules: a tied wrong-side line pair still ships unread at every gate but the
    Boolean's; the arc pair refuses everywhere.
  - The local battery gains a pair reading over the run's far ends, run again in pass 5′, and
    refuses with census findings (`CoincidentWedgesOverlap`).
  - It certifies a value-decided coincidence nothing records, which tier 3′ refuses
    (`UnrecordedContact`): the keel half passes tier 3 and fails tier 3′ with no records.
  - Once step 5 lands it is a duplicate to delete.

**D — A made symmetric: tier 3 reads the sides of both lines and arcs.**
- Pros: one rule for both, it lands now, and it closes the line gap too.
- Cons: A's last three cons remain, and the gate still never requires a record.

**B — main: refuse every curved `HigherOrder`.**
- Safe, but it refuses valid bodies (the keel), and lines still pass.

### The questions asked
- **Should lines and arcs split the same way?** Yes (sure), down to what backs them: a record,
  for both (PR 5967). Shared bounds back a line only in the interim.
- **Does a door that stops at tier 3 owe anything about sides?** None stops there by design. A
  finishing door owes sides on every coincidence its gate knows of; a door returning construction
  state owes nothing at rest; the unrecorded untied coincidence is step 5's. (likely)
- **What does a non-local reading at tier 3 cost?** Run time little (ties are rare). The cost is
  semantic and decides (likely): tier 3's verdict is local facts per entity, kept and carried under
  motion; a reading over a run's far ends is a fact of a *pair of cells*, the census's kind, and
  runs twice wherever tier 3′ runs.
- **The untied curved pinch:** alike (likely). Recorded, confirmation reads its sides; unrecorded,
  step 5. Under A, a wrong-side pinch refuses or ships by where its seams fall, a rule hinging on
  parametrisation: the sign of a reading in the wrong place.

### Confidence
- Recommendation C: **likely**.
- The premise facts (what the gate and confirmation read; which doors finish): **sure**, read in
  `validate.rs` `AtRestBody::validate`, `census/confirm_only.rs`, `boolean/ops.rs` `gate`, and
  `splitting/mod.rs`.
- "Ties are rare, so the cost is small": see the probe line in the next section.

## For the orchestrator

- **Probe** (`embedcorner/design-tied-arc-sides-tier-b` `329511dc5e`, never merge): logs every
  tied coincidence tier 3 passes and whether the two edges share both point keys. Run:
  `nextest --profile ci -p topo -p sweep` on the unit's head, 7657 passed, slow set (the keel rows
  among it) skipped. 59 tests reach one: 51 only line pairs on shared point keys (C reads their
  sides, nothing else changes); 1 a one-curve pair on shared keys (`bool5r2_wedge_reach::a_hairline_…`);
  9 line pairs nothing structural backs (an upper bound: the probe sees no records). Of those 9,
  four refuse by design already (`boolean_pinch_copies` ×2, `ring_carry_through_by_piece`,
  `records_cite_their_decision`, `pierce_strut_at_a_pinch`); the candidates to flip are
  `union_flush_onto_edge_contact` (a dangling null edge), `a_keel_wrapped_at_both_ends…::a_later_cut…`
  (the split's own pinch, owed a record), `a_wrap_tip_sits_on_its_faces_chart_singularity`, and a
  printing probe. So ties are rare and C's change cost is small. Slow set, other crates not run.
- **Brief corrections:**
  - The tier-3-only doors (`Body::revert`, the void door) are not gates. `validate_geometric` is the
    verdict that `finish` gives a body handed no records.
  - The split, the shell and the Boolean all finish through `finish`, which reads no sides. The
    Boolean adds a line-only sweep.
  - "Tier 3′ reads every touch for sides" is honoured only at `⊔` and in explicit
    `validate_pseudomanifold` calls.
  - The brief's "keel-slit cavity never finishes" is the split's slit half refusing at the
    split's own finish (`HigherOrder`). The reversed graft is the wrong-side witness.
- **Sequencing if Ev takes C:**
  1. The split records its slit arcs (the dispatched heldrecords row). Without it, C turns the
     keel half from a `HigherOrder` refusal into an `UnrecordedContact` refusal.
  2. Confirming an edge–edge overlap record reads its sides, lines and curves.
  3. Tier 3 hands found coincidences to the gate, and `settle` keeps one `Coincident` arm.
  4. Re-measure. Then the Boolean's `coincident_wedges_disjoint` can fall to the untied-line
     search that step 5 subsumes.
- **Keep from the unit under any answer:** ∖'s `CoincidentArcs` refusal before it reverts (it
  catches untied pairs too); the one wedge test `wedges_overlap_at`; and pass 5′ reading a
  recorded curved run's sides.
- **Not checked:** the shell verb's finish; crates beyond `topo`/`sweep`; editor-core, Python.
- I read neither PR 8189's body nor its review before forming this. The closed row
  `work/topo/revert-refuses-coincident-lines-but-reverts-coincident-arcs.md`, on the branch
  quotes the review's NOTE-3 and the orchestrator's ruling, and the brief pointed at it.

## Round 1

- **"Infers no record from shared bounds" is ratified, and C contradicted it** (sure). It came in
  with `a969fd87c0` on PR 5967, fork-log row 210. Ev approved it on 2026-10-28 ("1 is great, and the
  others also look good!"). The approval reads: "an op's coincident edges are recorded, straight
  or curved; the census's shared-bounds exemption retires once producers record." So the
  structural backing I gave lines is the interim exemption, not the final state, and I withdraw it.
  The `For Ev` above is corrected in place: a record backs a found coincidence, lines and arcs
  alike.
- **Today's straight slits under C:**
  - In the final state, each refuses `UnrecordedContact` unless its op records it.
  - While the exemption stands, they pass on shared bounds and the gate reads their sides. That is
    strictly more than today, which reads nothing, and refuses nothing new.
  - Retiring the exemption is a separate step, gated on the producers. That order is the one Ev
    already ruled.
- **What the retirement costs.** The probe's 51 shared-key tests come from three groups:
  - hand-built fixtures, about 20 tests (`tier3_tests` ×13, the slit-tip rows ×7), which add
    `Built::recording`;
  - the split's keel slits, rings and trees, and the apex split, about 9 tests;
  - the Boolean's slits, pinches and flush union (`a_doubled_line_does_not_revert`,
    `union_flush_onto_edge_contact`, `pierce_strut_at_a_pinch`, `boolean_pinch_copies`, review
    probes), about 20 tests.
  - So two producers, the split and the Boolean, each record the coincident edges it mints and cites
    its decision. The split's curved lips need the same record, so one change serves the keel and
    the straight slits alike.
- **Order:**
  1. Confirming an edge–edge record reads its sides, lines and curves. This closes A's
     `Ok(Tier3Prime)` on a recorded wrong-side pair, and it stands alone.
  2. Tier 3 hands coincident ties to the gate. The gate reads their sides, and refuses an
     unrecorded tie unless the interim exemption covers it, which covers lines only.
  3. The split and the Boolean record their coincident edges, and the keel finishes.
  4. The exemption retires, and the fixtures record.
  5. Step 5's search, which lets the Boolean's `coincident_wedges_disjoint` fold in.
- **A's report:**
  - We agree on the final state: C; record-backed, once the slip we shared is corrected; sides read
    at every confirmed overlap; tier 3 reads carriers only.
  - Two points move me:
    - A's `Ok(Tier3Prime)` probe. A bar that claims tier 3′ while reading no sides is a live defect
      apart from this question, and it should be filed (A names it).
    - For the untied pinch, the void door should read the cells it grafted against the host, once,
      and record the touch (DESIGN: "the cells a door made are read against the other pieces once,
      at that door"). That is better than leaving it to step 5 alone. I adopt it.
  - Where we differ is text only:
    - A keeps the README's tier-3′ sentence untouched. I proposed adding one sentence. Since 5967
      already decides "recorded, never inferred", A's choice is enough. The gate's reading belongs
      in the "where the code stands" paragraph, so I drop my addition.
    - A says tier 3 promises nothing about sides. The README's tier-3 item does state D1
      ("material sectors on one line are disjoint"), but as what the material decides, with tier 3′
      reading it. That is consistent with A, so it is no difference of substance.
