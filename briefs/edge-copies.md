# Lane: edge-copies — a split states the copies it makes of an edge in its plane

Read first:
- `CLAUDE.md`;
- `docs/prompts/implementer-discipline.md`;
- `briefs/common.md`;
- `[ev]` PR 9330 in full: its body holds the three designers' agreed `For Ev` sections, and Ev approved it as recommended ("sounds good!");
- the row `work/cleavetail/the-split-keeps-an-in-plane-edge-it-doubles-at-a-dead-key.md` (P1), including its 2026-12-15 section;
- the HELDRECORDS row that waits on it, `work/heldrecords/the-figure-eight-plate-fixture-touches-itself-along-its-pinch-and-is-finished-with-no-record.md`;
- the ratified text PR 9330 changed: `docs/DESIGN.md` `[topology.records]` and the `crates/topo/README.md` carry paragraph.

This is not a design question: Ev ruled. Build the agreed final state.

1. **Copy rows at the mint.** The chord join states each edge copy where it mints it: where the adjacency skip (`chord_join::JoinPlan`, `SegmentEdge::InPlane`) lets an operand edge stand in for one of a segment's two chords and mints the other, it logs `(copy, edge)`. A slit's or ring's two edges are both copies. Cover the closed-edge and ring-promotion mint sites too.
   - `SplitNaming` holds two checked lists of one shape, `Minted<VertexKey>` and `Minted<EdgeKey>`, each with its own `LineageRows` arm, as the Boolean's `NullEdgeCopies` is. They replace `vertex_pairs`, and `Minted::root`/`Descent` replace `original_of`'s hand chase and its cycle panic.
2. **One fate.** `Fate::Kept { at, copies }` and `Fate::Substituted(cell)` become `Fate::Held(cells)`, a non-empty list by type with no privileged member. Move every writer: `merge_faces`, `sweep::blend::naming`, `ops::fate_of` and the glue site, and the split. Move every reader: `landings`, `Fate::images`, `with_division`. The docs are restated to match the ratified text.
3. **The split's lineage** states every copied cell held by its copies, vertices and edges by one generic walk. A side whose part of the edge's neighbourhood is flat solid holds no image. No section face is listed as an image.
4. **The split's own coincident-pair records** (Ev's PR 5967 ruling) are read off the copy rows: two copies of one operand edge on one side. Retire the point-key readers: `Tree::slit`'s pairing, `Sides::edge_pairs`' `shared_segments`/`on_lines` branch, and `keel_pairs`. Each record keeps citing its coincidence row as today.
5. **A completeness check at the split.** Every cell a side holds is an image under the lineage, read through fusions, merges and joins as the carry reads it: kept, a copy, a piece, or a cell the cut minted (sections, chords, crossings). Otherwise the split refuses with a typed `FinishDesync`. Any carve-out you need is an unstated mint: state it instead.
6. **The carry is unchanged.**

**Pins.**
- `the_census_passes_on_each_split_sides_records` turns green; the above side's record count goes from 2 to 3.
- The keel ring and slit (`a_keel_wrapped_at_both_ends_splits_as_a_ring.rs`): a record citing the keel carries onto both copies, where today it refuses `Unmapped`.
- A box cut along a diagonal plane through two vertical edges, with a record citing one of them: it lands on each side.
- The completeness check, red on a hand-dropped copy row.
- The figure-eight row's own pins, and the split's tier 3′ gate row's slate: say what moves.

**Measure.** Run a hosted `probe.yml` per-test diff, base main vs head, over topo, sweep and editor-core at ε default and 1e-12, with the slow set on. Split sweep if it hits the 180-minute cap.
- Explain every moved verdict.
- built→refused must be none.

Branch: `heldrecords/edge-copies` off main.

Open a non-draft PR. Its body holds the mint sites found, the fate migration, the retired readers, the completeness check's carve-outs (there should be none), and the measurement table.

The state-sync is the last commit:
- close the CLEAVETAIL row;
- note on the figure-eight row what remains, or close it if its Owed is met;
- append a line to `work/heldrecords/log.md`.

Wait for `gate ok` to go green (GREEN's known main-reds are acceptable; name them), then report the head to `session_01BJC3B4hMz7j6aCEF4MEnj2` by `mcp__claude-code-remote__send_message` in plain text, and stop.

Review tier: a single FULL review.

Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.

Scratch refs go to `heldrecords/edge-copies-{base,measure,probe}-*`.

No email or personal identifier anywhere. Commit trailers are as your session's system instructions give them.
