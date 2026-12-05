## For Ev

**1. Is my argument answered by the other's?** In part, and I take that part.
- *Moves me*: "it keys the re-certification on the wrong fact: whether the killed edge has a
  carrier", and "a bitwise join is the degenerate case of the same join". I hold both: same bits
  on two point keys and 0.99999 ε apart are one act. My second thing was never the bitwise join.
  It is the join of two vertices on ONE point key, which their reply does not discuss.
- *Fails to*: "re-certifying … whenever the two points differ by even one bit". That is a gate
  asking "is this point that point, bit for bit" to decide whether a certificate is carried
  unchecked. You ruled on it for this same gate (`Body::certify_rebased_run`, which the kill's fan
  merge runs through): `work/topo/the-re-basing-gate-refuses-m7-8-where-nothing-moves.md`, "Ruled
  (2026-09-24, PR 3156)": "no bit-identity door for the re-basing gate".
- *Fails to*: "two descriptions of one act, selected by a stored type rather than by the data". My
  selector is no type on the edge: it is whether the two vertices sit on one point key.

**2. The checkable points, from the tree.**
- *A carrier-less edge between vertices on different point keys today?* None, and the tree calls
  that state a defect. `mev_null` puts the new vertex on the old one's key; the one hole found was
  filed P0 (`work/topo/a-null-edge-can-be-re-based-onto-a-distinct-point.md`: "what is lost is the
  null edge's MEANING … a zero-length edge at one point") and closed by `RebasedNullEdge`.
- *Who would read it in that state?* Readers that take the one point as given: `kev_merge_moves`
  ("whose two vertices hold one point"); `certify_rebased_run` ("one point by structure");
  `pcurves/lift.rs` (a null half "is a point … left out of the chain"). Each needs a second reading.
- *What keys the kill's re-certification?* Mine: nothing at the kill; a null joint's mint required
  one key. The move before it is keyed on the point keys differing: structure, neither a decision
  nor a saving, since on one key there is one stored point and nothing to certify against another.
  On two keys the band verdict decides, and re-certification always follows a join. Theirs: the
  bits. Where equal, the skip is a saving of work, not a decision; it is still the read PR 3156
  refused, and today's code makes no such saving (every `fuse` kill re-certifies, same bits or not).
- *`Body::share_point`, `zip::share_points`.* They put vertices the band read as one point onto one
  key ("each pair's gap decided Zero there first"), for a pinch's vertices, which stay distinct:
  no edge minted, nothing killed. So "decide the coincidence, then hold the point once" already
  exists as an act of its own, with no joint in it: my first step, homeless under ONE act. Its
  debt is unpaid: the rebind re-certifies no edge, though the points "may differ inside the band".

**3. My position now: unchanged in substance, and narrower.** I keep: a carrier-less edge stands
at one point key, always; identifying two point keys (decide by margin, move one vertex onto the
other's key, re-certify the edges ending there) is its own step, the step `share_points` also
needs, and `fuse` runs it before the joint. `fuse` is still one act as its callers see it. If the
other side reads "the point keys differ" where it wrote "the bits differ", all that is left
between us is where inside `fuse` the move happens. The question for you, in a sentence I believe
each side would sign: **from its mint to its kill, may a carrier-less joint stand between two
vertices on different point keys, with the kill moving one onto the other and re-certifying, or
must the move come first, so that a carrier-less edge is always at one point key and its kill
never moves anything?** Only if you take the first is there a second question: may that kill skip
the re-certification where the two points have the same bits, which reopens PR 3156.

**Confidence.** The bit-keyed kill is what PR 3156 ruled on: sure (the row and the gate's docs).
Three readers would need a second reading: likely (read, not run). Move-first: likely.

## For the orchestrator

- **For move-at-kill, fairly**: it keeps today's order (fan re-certified after the `mef`) and is
  one step fewer. Whether the two orders can differ in a verdict is unmeasured.
- **Against move-first, fairly**: same-bit pairs on two keys (53,040 of 53,232 measured) are
  re-certified with a foregone result, as today. The saving that needs no bit read is one key
  where the point is made (the revolve's copy; a crossing inserted once).
- **`share_point`'s unpaid debt** stands however item 3 is ruled: probe the rebinds whose points
  differ; a row for the slate that owns `topo/src/boolean`. Not checked: the tquery row on
  `query.rs`'s `same_point_bits`; that no door rebinds one end of a live null edge.
