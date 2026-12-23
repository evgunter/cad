# Reconciliation round 3, designer B

## Recommendation

**I move to A's split (likely), with one amendment that both our texts need (sure): "has no curve or area tie" must be asked of a shell *and one other solid*, never of the shell alone.** Between two solids, no side is read at a point tie.

## 1. Does A's argument hold?

**Yes, per pair of solids.** A shell is a connected surface with one vertex per cone, so removing points leaves it connected.

- **Point and curve ties to one solid.** Only the curves and areas cut the shell. Each piece they leave borders a stretch of one, not just a point, so the sides read there decide every piece. The point ties owe nothing.
- **Several solids: as worded, it passes an overlap.** Take a block A seated on a block B, both buried in the material of a third solid C.
  - A and B each hold an area tie, to each other, so neither is probed.
  - C's own shell is probed and reads outside both.
  - Nothing crosses, so the overlap passes. Touching C's wall from inside at one point changes nothing.
- **My round 2 rule 6 has the same fault.** Asked per pair, A has no curve or area tie to C, so it is probed against C and refused.

**One condition on the probe:** its point must be off the ties. `buried` probes a vertex, and every vertex of a shell can be a tie (a tetrahedron touching its cavity's wall at its corners). It must be able to use a point inside a face.

## 2. Does the search need sides at a point tie?

**No, but it sometimes needs a different fact there.**
- **Where a separator through the point parts the two faces' corners**, the point alone is enough. That is the stubs' case: their corners are opposite sectors of one tangent plane. It should generalise to corners that part at first order (likely; I measured only the stubs).
- **Where the two corners overlap in one tangent plane** (a ball on a plate, two crossed rods), first order does not part them. The search then needs the relative curvature decided, as `[topology.tiers]` says for two faces at a vertex.
- **That curvature is not a side.** It says the sheets part, not which side the material is on: a ball touching a larger ball from inside parts just as well. So the search never replaces the probe, and never needs the side.

## 3. The sided-tie rule under the split

- **Owed at a point tie:** its place confirmed, the faces that meet there, and the relative curvature where corners overlap. The search accepts it as shared on those. It carries no side and cannot be used as evidence of one.
- **Owed at a curve tie or area rim:** a sided tie, as in round 2.
- **What makes a missing probe refuse:** the verdict on two solids is a value built from one entry for **every shell of each against the other solid**, listed from the body's shells and not from its ties. An entry is one of three:
  - the boxes are apart;
  - a sided curve tie or rim between that shell and that solid;
  - a decided outside point.

  A shell with no entry leaves no verdict to return, so the gate refuses, naming the shell and the solid. A point tie does not fill an entry.

## 4. What moved me

- **The side reading has no other user there.** My case for reading at ties was that the search and the in-solid gate use the reading anyway. At curve ties the search does. At a point between solids it needs at most the curvature.
- **A's split is structural.** My objection to two means was that readability would choose between them. Here the kind of tie chooses, before anything is read, and no piece is decided twice.
- **My reader needed more than I first said:** both solids' faces in one link, and a check that the region in front is outside both. A probe needs neither.
- **What I give up** is one rule for ties within and between solids. The text should state the asymmetry: within one solid there is no other solid to be outside of.

**Ratified text.** README C2's "every meeting is read for sides by the one touch analysis" (PR 3422) changes for point ties between solids. Its principle, that a record licenses a coincidence and never a side, stays: the probe supplies the side. This should be put to Ev explicitly.

**Door census list.** The whole-link reading of two solids comes off. For touches between solids, so do the vertex, point and edge-crossing parts of `the-edge-edge-and-point-record-confirms-read-no-material-sides`; its edge–face part stays. All of that row still stands within one solid.

## Confidence

- A's argument per pair of solids: **sure**. The seated-blocks counterexample to the per-shell wording: **sure**.
- The split over my all-ties rule: **likely**.
- The search needing no side at a point: **sure** as an argument. That it certifies every such touch doors build: **unsure**, measured on the stubs only.

By hand and by reading; nothing built or committed.

