# PR 7573: a MAJOR from the delta review of c58b8f5294, with the ruling

Confirm receipt in one line. It concerns `b0fa34851c8` (the memo key reading past a lone-vertex ring), which I had ruled stays in this PR. It still does, corrected. Build it on top of your merge of main; it joins the one push.

## The finding, as the reviewer sent it

**MAJOR (DEMONSTRATED; claim 8): the memo key's lone-ring skip makes the two doors disagree on a plane face.** `memo::FaceInputs::gather` now skips every `LoopBoundary::Empty` loop ("no lane reads it"). The planar lane still reads it: `planar::tessellate_planar` → `loop_ids` → `walk::loop_edges` → `walk::loop_half_edges`, which refuses `EmptyLoop`.

So a plane face holding a lone-vertex ring has the same key as its ring-free twin. When the twin has been meshed through the same memo first, `tessellate_with` serves the ringed face from the memo while plain `tessellate` refuses it.

Probe: my test file `crates/mesh/tests/review_probes.rs`, `review_lone_ring_doors`. It uses `lift_probes`' own construction (rod(1, −2, 4), `mev_line` with `MevSite::Fan` from the outer loop's first half-edge, then `kemr`, then `mint_pcurves`; `topo::validate` passes), striking the vertex into the top cap (a plane) at (0.3, 0.2, 2):
```
RING top cap δ 0.1:  plain Err(EmptyLoop{face 1v1}) | memo fresh Err(EmptyLoop) | twin first Ok then ringed Ok((4 patches, check_mesh true))
RING top cap δ 0.01: the same
RING wall δ 0.1/0.01: plain Ok | memo Ok | twin-then-ringed Ok   (the case the PR's row pins)
```
On the merge-base both doors refused (the key's walk refused first), so this disagreement is new with b0fa34851c8. It breaks lib.rs' memo promise (a memo-assisted mesh is byte-identical to `tessellate`'s, refusals included). It is reachable only where a lone-vertex ring sits on a face whose lane walks every loop: planar, and the rectangle lane's `traversals` by reading. No kernel door is known to mint one, which tempers how much it matters but does not change that the contract is broken.

## Ruled

The reviewer is right, and the defect is in what the key does with such a loop, not in keeping the change. Skipping the loop makes a ringed face and its ring-free twin one key, so the memo can serve one for the other; refusing in the key's walk (the merge-base) made the two doors disagree the other way on a wall.

- **The key reads a lone-vertex ring as a fact of the face**: it neither refuses on it nor skips it. Each loop whose boundary is `LoopBoundary::Empty` folds a marker into the face's key (and whatever of it identifies the loop without a walk: say what you choose and why it is enough), so a ringed face never shares an entry with its twin, on any lane.
- **What each door then answers is the lane's own answer, alike through both**: the wall meshes (the trimmed lane reads past the ring), and a plane face or a rectangle-lane face that walks every loop refuses `EmptyLoop` through `tessellate` and through `tessellate_with`, fresh and after its twin. Whether those lanes should mesh such a face is the lone-ring row's unit, not this PR's.
- **Rows**: the reviewer's probe as a committed row (the top cap and the wall, plain, memo fresh, and twin first then ringed, at two δ: the same answer through every door, byte for byte where it meshes); a rectangle-lane face holding such a ring if one can be built with the same construction; and the mutant "the key skips the loop" red on it.
- **Check the class**: every place `FaceInputs::gather` (or any other key) drops or defaults something a lane reads. Say what you looked at.
- The lone-ring row's dated line is corrected to say what the key now does.

Put the finding, the cure and the row in the PR body under the merge section.
