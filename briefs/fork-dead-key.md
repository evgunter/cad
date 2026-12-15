# Design question: what a split's lineage states for an edge lying in its plane

You are a designer lane. Read `docs/prompts/designer.md` IN FULL first, by path; it binds you. Then:
- `CLAUDE.md`;
- `docs/DESIGN.md` `[topology.records]`, `[topology.tiers]` and `[operations.operators]`;
- `crates/topo/README.md`: tier 3′ and the carry paragraph (how a door carries its operand's records through its lineage);
- `crates/topo/src/lineage.rs` (`Fate`, `Lineage::fate`, and what each fate promises its readers);
- `crates/topo/src/splitting/finish.rs` (`Sides::lineage`, `SplitNaming::vertex_pairs`, `SplitResult::carry_contacts`);
- `crates/topo/src/boolean/records.rs` (`landings`, `CarryRefusal`);
- the join's trace readers, `Sweep::section_kind` and `Sweep::strip_spurs`.

Use `git log --all -S'<short phrase>' -- <file>` to find who wrote ratified text and whether Ev asked for it.

**The problem.** A split cuts a body by one plane into its two sides and states, through its lineage, what became of each operand cell. Readers of the lineage include the record carry (each side is gated at tier 3′ against the contact records it holds) and the naming layer.

When an operand edge lies in the split's plane, the lineage states no fate for it, so `Lineage::fate` reads it as `Kept` under its own key. Two witnesses, both in the row `work/cleavetail/the-split-keeps-an-in-plane-edge-it-doubles-at-a-dead-key.md` (read it whole on `origin/main`):
1. **A slit or a zero-area ring** (`crates/topo/tests/a_keel_wrapped_at_both_ends_splits_as_a_ring.rs`, the box less the V-trench). The edge dies on the side that held it, and the other side gets two coincident edges over it, each holding the whole line. Neither side holds the edge's own key, and a record citing it refuses `CarryRefusal::Unmapped`.
2. **The figure-eight plate split through its pinch** (`crates/topo/tests/a_figure_eight_hole_cut_through_its_pinch.rs`, `x + y = 0`). The edge is kept on one side, and the other side holds a chord the join minted along it. The lineage names the vertex copies (through `SplitNaming::vertex_pairs`) and no edge copy. So the edge–edge record of the pinch has no image on the second side, and that side's tier 3′ refuses `UnrecordedContact { EdgeEdgeOverlap }` at every ε. Pinned red: `the_census_passes_on_each_split_sides_records`. A HELDRECORDS P1 row (`work/heldrecords/the-figure-eight-plate-fixture-touches-itself-along-its-pinch-and-is-finished-with-no-record.md`) waits on this, and the split's tier 3′ gate waits on that row.

Related ruled context, to read for what it settled rather than as a constraint:
- the split records its own coincident edges (a slit's two edges, a ring's), per Ev's ruling on PR 5967;
- what a split owes a record whose cells its plane parts was weighed in an earlier fork; find it in `docs/DESIGN-FORK-LOG.md` and its row `work/doctail/a-record-the-split-parts-has-no-consumption-rule.md`.

**What needs deciding:** what the split's lineage says about an operand cell that lies in its plane, and what becomes of the records citing it on each side, as a final state of the code. That covers topo's lineage and its `Fate`s, the split's naming of its copies, the carry, and the README text.

The question may sit at another layer. For example:
- whether `Fate`'s vocabulary is missing a concept;
- whether the split should state the edge's images at all, or the join should;
- whether vertices and edges should be named by one mechanism.

That is yours to judge.

Constraints:
- Read only. Change nothing, push nothing, and write nothing in the repo or the session scratchpad.
- Private scratch: `~/.local/share/cad-work/heldrecords/deadkey-designer-<your letter>/`. Do not read anything else under `~/.local/share/cad-work/heldrecords/`.
- Report per `docs/prompts/designer.md` §5, ≤150 lines.
