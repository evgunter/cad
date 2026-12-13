## For Ev

**Recommendation (likely). The approximating face's bound is stored on the body's record of that face (its surface slot), and the finish reads it wherever what it bounds is unchanged, as it reads an edge's certificate.** You already ruled this, for every certificate held in memory, on PR 7182. The last open point needs no new ruling, only that sentence carried through to faces.

**Terms.**
- *Approximating surface* (`Surface::Approx`): a spline fit of a surface that has no exact spline form (an offset of a spline), its description, and its parameter window.
- *Its bound* (the offset certificate): the certified distance between the fit and the description.
- *Support*: the exact data a certificate reads. Here that is the description, the fit, the window and the run's tolerance.
- *Finish*: the one gate that derives a body's verdict.
- *Slot*: the body's record of one face's surface.

**Provenance.**
- On PR 7182 (2026-11-20) you were asked whether a stored certificate may be reused. You answered: "if just saved in memory, yes certainly we can trust our own caches."
- Commit `308ad0814b5`, merged with that PR, rewrote OFFSET-DESIGN O5:
  - It replaced "Tier 3 never trusts a stored certificate: `validate.rs` re-runs the O3 derivation on every `Approx` face on every call … The stored `OffsetCertificate` is provenance, kept for reporting".
  - With "**The validator reads a certificate by its support, per face as per edge.** … it is read wherever that support is bit-identical, and derived wherever it is not".
  - The same commit put the same rule in DESIGN's at-rest validity row.
- That is the later redesign, in your words. Two texts were never brought up to it:
  - DESIGN `[surfaces]` still says the bound is "re-derived per face and never trusted from storage". It is the older sentence and is left over.
  - `topo::validate`'s comment ("recomputed … on EVERY call, and the stored certificate is not read") describes code that was not rebuilt for faces. The unit that built PR 7182's rule (`work/sect/a-certificate-is-read-by-its-support.md`, closed) covered edges and loci.
- So the two sentences do not conflict as equals. The redesign wins, and what it replaced stays where it was missed.

**The two final states, whole.**

*Slot (recommended):*
- Stored: the bound, on the slot.
  - It is empty at a dual by type, as an edge's is.
  - It is never inside `Surface`, which stays geometry in every variant.
- A finish meeting an approximating face of a finished operand reads the stored bound if the face's support is bit-identical. Otherwise it derives it (O3's grid).
- A gather reads each member's bound, as it reads each member's edge certificates (the agreed state of `the-gathers-finish-re-derives-certificates-its-moved-members-carry`). It derives only what the merge adds.
- A face moved by an isometry: the move carries the bound with the face, as it carries edges' and rows' certificates. A finished body moved stays finished.
- At a copy-out from a dual, the base's slot earns the bound once.
- Who reads it: the finish and the gather.
- Sentences that change:
  - `[surfaces]`' "re-derived per face and never trusted from storage" becomes "read by its support (O5)".
  - DESIGN's validity row reads "an edge's, a pcurve row's or an approximating face's certificate is carried by every door that keeps its support".
  - O2's "carrying … plus a certificate" moves the certificate from the surface to the slot.

*Nowhere:*
- Stored: nothing.
- Every finish derives every approximating face's bound on every call. That includes a gather, and the first finish after a move.
- Who reads it: no one.
- Sentences that change: O5's "per face as per edge" (your PR 7182 ruling, withdrawn for faces), the validity row's carry rule (which then excludes one kind), and O2.

**Cost of being wrong.**
- Slot, if wrong: one field carried through moves and copy-outs that a finish reads only on bit-identical support.
- Nowhere, if wrong: every finish pays a per-face grid that its own code calls "a real cost", and faces become the one certificate that is not read by its support.

**The storing door's proof types (`Proposal`, `Held`, `Along`, `Bisected`, `Advance`): they derive the projection, and the hand-written views go (likely).**
- These are the working state of a search: a candidate, the bracket it lies in, and the reach around it, held between the search and the door that admits it.
- The projection to the value channel has a sentence for them: a dual's proof, read on its value channel, is the base's proof bit for bit.
- The review that took them off the old trait objected to the inclusion into `Interval`, which has no sentence. It did not object to the projection.

## For the orchestrator

**Point 1. My recommendation stays at slot.** The other designer's reason is answered: it rests on two texts that the later ruling superseded.

Checked:
- `308ad0814b5`'s diff (O5 before and after, and the validity row).
- PR 7182's title ("a bit-identical certificate this process derived is not re-derived at every door").
- Ev's comment quoted above, then "great!", and the orchestrator's record "Answer recorded: yes".
- O5 as it stands at `4cc574df47` (README around line 2346): "one the kernel derived in this process is read wherever that support is bit-identical, and derived wherever it is not … Where the support has moved, `validate.rs` re-runs".
- `validate.rs` near line 8457: the comment still says "EVERY call … not read … the alternative — trust-on-read for surfaces only — would make this the one unchecked claim". That is the code not yet built to O5, not a ruling.
- The provenance of `[surfaces]`' "never trusted from storage" could not be traced: the clone is shallow, and every `-S` hit is a graft merge (earliest 2026-11-21, `adb7ec1291`). Nothing reconciled it after PR 7182, so I treat it as the older clause that was left behind (likely, not proven).

On the question beneath it:
- The bound is a certificate in `[one-way.places]`' sense. O5 says so in so many words ("per face as per edge").
- "Nowhere" is not where O5 left things. It reverses Ev's ruling for one kind.
- If you put it to Ev anyway, the two one-line costs are in the Ev section.
- One caveat for the implementing unit: carrying the bound under an isometry inherits the rounding-scale under-claim filed in `a-plain-build-carries-certificates-that-claim-less-than-the-record-as-it-stands-earns`. That row settles it for edges, rows and faces together.

**Point 2. I move back to "derive the projection" (likely).**
- What moved me was the fact you supplied, not the other report's position. My round-3 reason ("a door's working state, not stored records, so they derive nothing") was a category line. The derive is a total map of numbers, and a record that has a projection sentence earns it, stored or not.
- The pin that kept the views private was against `crossed_to(&dyn Lift<T, U>)`, which let any caller cross a proof by any map. Once the map is fixed by the door's type, the only crossing on offer is the one the review had no objection to.
- The other report's reason (five hand-written field-by-field views are what the derive exists to replace, so a field added to `Proposal` maps by the compiler) then stands, and `[one-way]` agrees.
- Residual (unchecked): a derived impl of a public trait is public, so any crate could project a dual's proposal to its base. I see no harm: the image is the base's proposal, still unadmitted until the base's admit door checks it, and that door is bounded `Certifies`. The storing-door reviewer should confirm that privacy was wanted only against the inclusion, before the views are deleted.

**Nothing waits on a build.** For the implementing unit, a reading worth taking: whether any finish path today already skips the O5 grid for an unchanged face. I expect none, given `validate.rs`' comment.

**Correction to my own round 3.** I cited `[one-way.places]` as "the later and more general text" without provenance. It is now established: `308ad0814b5` / PR 7182, on Ev's ruling.
