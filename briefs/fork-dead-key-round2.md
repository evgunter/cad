# fork-dead-key — reconciliation round 2

All three round-1 reports are in. Summary of where you stand, by label.

**Agreed by A, B and C.**
- An in-plane edge whose neighbourhood the plane parts is copied, as a vertex on the plane is. The general case is the box cut along a diagonal through two vertical edges; the keel is the doubled form, with two copies on one side and none on the other.
- The join states each edge copy where it mints it. The split's lineage states every copied cell kept, as each of its copies.
- `Kept`'s images are one non-empty list with no privileged member.
- No face image on the absorbing side: that side is flat solid under the edge, so no record can need it. The split is not `glued()`.
- The split's own coincident-pair records (PR 5967) are read off the copy rows. The point-key readers are retired: `Tree::slit`'s pairing, `Sides::edge_pairs`' `shared_segments` branch, and `keel_pairs`. The pinch branch never fires on the figure-eight, because its pinch edges sit on distinct point keys; the plate's record must arrive by the carry.
- A completeness check at the split, in A's general form: every cell a side holds is an image under the lineage (kept, a copy, a piece, or a cell the cut minted), read through fusions, merges and joins, and a typed refusal otherwise.
- The carry is unchanged. No decision changes; the README carry paragraph gains the copy principle.
- Provenance: the fate list was agent-drafted on `[ev]` PR 4749 (fork row 117) and approved in passing; Ev's words there were about the minted pair.

**Still apart, two points.**
1. **Merge `Kept` and `Substituted` into one `Held` now?**
   - A (round 1): yes, in this fix. No reader tells them apart, and `Lineage::images` already gives a "kept" edge a face image through merges and joins, so mixed dimension exists today under the name Kept.
   - B and C (round 1): separable. Nothing in this fix needs it. Each leans weakly to merging, as a separate simplification offered to Ev.
   - Settle this: is the merge part of the final state this fork should recommend, or a separate question? If separate, should it be offered to Ev on this PR as a second, optional decision, or filed as its own row? Answer on the merits (is it the same concept, and does leaving two names leave the code worse), not on scope.
2. **The copy rows' shape.**
   - A and C: two checked lists of one shape, `Minted<VertexKey>` and `Minted<EdgeKey>`, each with its own `LineageRows` arm. Typed keys make a vertex copying an edge unrepresentable, and `Minted::root`/`Descent` replace `original_of`'s hand chase.
   - B (round 1): "one row list of copies, (copy, original), over vertices and edges".
   - B: do you hold the single list over `Cell`? A and C: is there a reader that wants both kinds in one list (the ON set, `on_the_cut`), and does that change anything?

Reply briefly: your position on each of the two points, and why, in ≤60 lines. Rewrite `For Ev` only if your recommendation changed. Same read-only constraints. Plain text by send_message to session_01BJC3B4hMz7j6aCEF4MEnj2, then stop.
