# Which tier reads the sides of two arcs of one curve tied at a vertex

## For Ev

**Recommendation (likely): tier 3 finds the coincidence; the at-rest gate reads its sides. Lines
and arcs are treated alike.**
- Where two edges leave a vertex along one carrier, tier 3 reads a **coincidence**: one line, or
  one curve by the census's one-curve reading. It is not a tie, so tier 3 keeps no fact of it,
  refuses nothing for it and reads no sides.
- Tier 3 passes it on to the gate. Every door's at-rest gate (`finish`) reads each such pair for
  sides with the census's one wedge test, as it reads each of the body's contact records.
- The gate also refuses a found coincidence that nothing backs. A line pair is backed by a record
  or by shared point keys at both ends (today's reconstruction rule). An arc pair needs a record.
- Two arcs on two curves that tie past second order still refuse `HigherOrder`.

Terms: a **tie** is two edges leaving a vertex along one ray, which tier 3 reads one order down. The
**gate** is `finish`, which every door that returns a finished body pays: tier 3, plus
confirmation of the body's records. The **census** is tier 3′'s global reading of touches.

### Premise check (sure)
- **No door stops at tier 3 by design.** Every door that returns a finished body pays one gate:
  `finish`, which is tier 3 plus confirmation of the records the door hands it.
  - That confirmation (`census::confirm_only` → `confirm_edge_edge`) checks that a recorded pair
    meets. It reads **no sides**, for lines or for curves.
  - Sides are read in two places only:
    - the Boolean's extra line-only sweep (`coincident_wedges_disjoint`);
    - the full census, which runs at `⊔` (`finish_assembled`) and wherever a caller asks for
      `validate_pseudomanifold`.
  - So what stops wrong sides is not which tier a door runs. It is whether a door's gate reads
    sides at all, and today only the Boolean's does, and only for lines.
- **`Body::revert` and the void door are not gates.** They return construction state. What they
  leave is read by the finish of whoever uses it, so they owe nothing at rest. The split, the
  shell and the Boolean are the gates.
- **The straight-pair pass contradicts ratified text.**
  - DESIGN `[topology.tiers]` item 3, ratified on PR 8059, makes a tied vertex legal "only where
    the tangency is jet-determinate".
  - Two lines along one ray are not jet-determinate. `settle` passes them silently
    (`Settled::StraightPair`), an exception agent-written in a delta fix and never put to you.
  - The unit adds a second exception (`OneCurve`) beside it.
- **The issue points at a reading with no owner.** The README's tier-3 paragraph promises D1 ("the
  material sectors on one line are disjoint"). Tier 3′ is assigned to read it ("reads every touch
  for sides"). Yet only the Boolean (for lines) and `⊔` actually read it.
  - Tier 3's tie reading is the one place every gate already *finds* coincident edges, for free and
    locally. Nothing acts on what it finds.

### Ratified text this changes
- **README, the sentence near line 829** (PR 4795, approved by you). Keep it as it is and add one
  sentence after it: "Tier 3 finds the coincident edges that leave a vertex along one carrier and
  keeps no fact of them. Every at-rest gate reads each it finds for sides, as it reads each of its
  records, and refuses one that neither a record nor, for lines, shared point keys back."
  - This extends side reading to the gate. It retires nothing the sentence decides.
- **DESIGN item 3, after "and so is a tied vertex"**, add: "Two edges along one carrier there are a
  coincidence, not a tie: tier 3 finds them and the gate reads them as tier 3′ does." This states
  the exception that the code makes silently today.
- **The finished-body paragraph** ("tier 3′ over its records"): the gate's bar covers its records
  *and* the coincidences tier 3 found. Confirming a recorded overlap now reads its sides too. A
  record answers for the run, never for its sides, which is the unit's own wording in pass 5′.

### The answers, as final states
**C — recommended: tier 3 finds, the gate reads, lines and arcs alike.**
- What becomes true:
  - Every finished body, whatever door built it, has every coincidence its gate knows of read for
    sides. The gate knows its records and every coincidence tied at a vertex.
  - A wrong-side tied pair, line or arc, is never certified.
  - A coincidence decided from values ships recorded, as `[coincidence]` already requires. It
    does not ship as a silent pass.
- The keel finishes once the split records its slit's two arcs. README already owes that ("the op
  records them, straight or curved alike";
  `work/heldrecords/a-curved-slit-fails-tier-3-prime-on-its-two-coincident-arcs.md`, P1,
  dispatched). The record's confirmation then reads the right side as disjoint and passes.
- Straight slits keep passing with no record, by shared point keys, and their sides are now read.
- What it leaves open: an untied coincidence that nothing records (the untied curved pinch, or an
  untied line overlap outside a Boolean). That gap is exactly plan step 5,
  `the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build`, already filed.
- The code: tier 3 calls the one-curve reading only to classify the pair. `ee_overlap_sides` and
  `curved_overlap_sides`, which the unit already reduced to one test (`wedges_overlap_at`), move to
  the gate's confirmation. `settle` loses both exceptions in favour of one arm, `Coincident`.
- Reversible: it is the stricter of the answers, and relaxing it later is easy.

**A — the unit: tier 3 reads the sides of a tied one-curve pair itself; lines stay as today.**
- Pros:
  - It lands now, and the keel finishes now with no record.
  - Every gate stops a wrong-side tied arc pair.
- Cons:
  - Lines and arcs get opposite rules. A tied wrong-side line pair still ships unread at every gate
    but the Boolean's; a tied wrong-side arc pair refuses everywhere.
  - Tier 3, the per-entity local battery, gains a pair reading over the run's meeting point and
    far ends. That reading runs again in pass 5′ wherever tier 3′ runs.
  - Tier 3 then refuses with census findings (`CoincidentWedgesOverlap`).
  - Tier 3 certifies a value-decided coincidence that nothing records, which tier 3′ then refuses
    as `UnrecordedContact`. The keel half shows this: tier 3 passes it, tier 3′ with no records
    refuses it.
  - Once step 5 lands, the census reads every touch at the gate, and A's tier-3 reading becomes a
    duplicate to delete.

**D — A made symmetric: tier 3 reads the sides of both lines and arcs.**
- Pros: one rule for both, it lands now, and it closes the line gap too.
- Cons: A's last three cons remain, and the gate still never requires a record.

**B — main: refuse every curved `HigherOrder`.**
- Safe, but it refuses valid bodies (the keel), and lines still pass.

### The questions asked
- **Should lines and arcs split the same way?** Yes (sure). The one difference is what backs them:
  shared point keys suffice for a line, and a curve needs a record ("two arcs between two shared
  points need not be one arc"). A shared curve entry is the alternative already put to you in the
  curved-slit row.
- **Does a door that stops at tier 3 owe anything about sides?** None stops there by design.
  - A finishing door owes sides on every coincidence its gate knows of.
  - A door that returns construction state (revert, the void door) owes nothing at rest.
  - The gap left is the unrecorded, untied coincidence, which step 5 owes. (likely)
- **What does a non-local reading at tier 3 cost?**
  - Run time is small: ties are rare.
  - The cost is semantic, and it decides (likely). Tier 3's verdict is a set of local facts per
    entity, kept with the body and carried under motion. A reading over the run's far ends is a
    fact of a *pair of cells*, which is the census's kind of fact. It also runs twice wherever
    tier 3′ runs.
- **The untied curved pinch:** treat it alike (likely).
  - Recorded, the gate's confirmation reads its sides.
  - Unrecorded, it waits on step 5, as an untied line overlap does.
  - Under A, whether a wrong-side pinch refuses depends on where the seams fall. The same circles
    turned 50° apart ship. A rule that hinges on parametrisation is a sign the reading sits at the
    wrong place.

### Confidence
- Recommendation C: **likely**.
- The premise facts (what the gate and confirmation read; which doors finish): **sure**, read in
  `validate.rs` `AtRestBody::validate`, `census/confirm_only.rs`, `boolean/ops.rs` `gate`, and
  `splitting/mod.rs`.
- "Ties are rare, so the cost is small": see the probe line in the next section.

## For the orchestrator

- **Probe** (branch `embedcorner/design-tied-arc-sides-tier-b`, commit `329511dc5e`, never
  merge):
  - It logs every tied coincidence tier 3 passes (`StraightPair` / `OneCurve`), and whether the
    two edges share both point keys.
  - The run was `cargo nextest run --profile ci -p topo -p sweep` on the unit's head.
  - The result: 7657 tests passed, with 1809 slow-set tests skipped, the keel rows among them.
  - 59 tests reach a tied coincidence at tier 3.
    - 51 carry only line pairs on shared point keys. C's gate would read their sides and nothing
      else would change.
    - 1 carries a one-curve pair on shared point keys
      (`bool5r2_wedge_reach::a_hairline_revolve_of_a_dimpled_ring_refuses_typed_at_the_props_door`).
    - 9 carry line pairs that nothing structural backs. That count is an upper bound, since the
      probe does not see records.
      - Four of them already refuse by design: the `boolean_pinch_copies` pair,
        `ring_carry_through_by_piece`, and the `records_cite_their_decision` and
        `pierce_strut_at_a_pinch` rows.
      - The real candidates to flip are four: `union_flush_onto_edge_contact` (a dangling null
        edge), `a_keel_wrapped_at_both_ends…::a_later_cut_across_the_ring_builds…` (the split's
        own pinch, owed a record), `a_wrap_tip_sits_on_its_faces_chart_singularity`, and a
        printing probe in `review_blend_k_rk_probes`.
  - So C's cost of change is small, and ties are rare, which bears out the "cost is small" claim.
  - The slow set and the other crates were not run.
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
- **Not checked:**
  - whether the shell verb's finish ever holds a tied coincidence;
  - the full fast set beyond `topo` and `sweep`;
  - the editor-core and Python doors.
- I read neither PR 8189's body nor its review before forming this. The closed row
  `work/topo/revert-refuses-coincident-lines-but-reverts-coincident-arcs.md`, on the branch
  quotes the review's NOTE-3 and the orchestrator's ruling, and the brief pointed at it.
