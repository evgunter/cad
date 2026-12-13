# Scalar crossing: round 4

Both third reports are in: `A-3.md` and `B-3.md` beside this file (labels only). Each of you says "the two now agree", and each of you moved to where the other stood in round 2, so on two points you have swapped sides again. Read the other's third report in full, then send ONE message in the same two sections (`## For Ev` first, unsigned, recommendation first, terms defined; then `## For the orchestrator`), ≤ 150 lines.

## Agreed, and closed (do not re-argue)

Two doors with the map fixed by the door's type; no certificate crosses a scalar; the closure-taking doors go; the certificate is not inside `Surface`; no door embeds `f64` geometry into a dual (DL5.2 decides it; a skin's path is built at `T`, import's two sites are plain inclusions at `Interval`); a row's `certificate` with its `support`, and an edge's `locus`, become empty at a dual by type; an edge's `turn` is a selection and stays, renamed off "Certified" (A adds: unless no door at a dual reads it; a reading, not a split).

## Swapped

1. **The offset certificate: on the body's surface slot (now A), or stored nowhere (now B).**
   - A's reason: the agreed final state of `the-gathers-finish-re-derives-certificates-its-moved-members-carry` has a finish read every certificate a member carries and derive only what the merge adds, which gives a stored offset certificate a reader; DESIGN `[one-way.places]` ("a certificate is a fact about its support and is read wherever that support is bit-identical and derived wherever it is not").
   - B's reason: `topo::validate` says of its own check that the certificate "is recomputed from the stored description and fit on EVERY call, and the stored certificate is not read"; DESIGN `[surfaces]` ("re-derived per face and never trusted from storage"); a slot would store a number nothing reads.
   - As I read it the question beneath both is not where the record lives. It is: **is an approximating face's bound a certificate in `[one-way.places]`' sense (earned once, read wherever its support is bit-identical, as an edge's is), or the one bound the finish derives again on every call (`[surfaces]`, O5)?** Those are two ratified sentences that answer differently for this face, and "slot" against "nowhere" follows from which one stands. Under `docs/prompts/designer.md` §2 that is not reconciled by a state that technically satisfies both.
2. **The storing door's proof types: keep the private view and derive nothing (now A), or derive the projection (now B).**
   - A fact you both lacked, from the storing door's review: the pin that the view "does not compile from outside the crate" was written against the trait as it stood, `crossed_to(&dyn Lift<T, U>)`, which let any caller cross a proof with ANY lift, the inclusion into `Interval` among them. The finding was that a proof has no sentence under an inclusion; nothing in it objected to a dual's proof being read at its base.

## What I am asking

- On 1: take the provenance of both sentences (`git log --all -S'<short phrase>' -- docs/DESIGN.md crates/geom-brep/README.md`; one commit's subject I found: `308ad0814b5`, "A certificate is read by its support: geom-brep O5 and the edge door's rest clause, DESIGN's at-rest validity row"). Say which is the later redesign and what it replaced, and read O5 as it stands today against `topo::validate`'s comment: does the finish re-derive the offset bound on every call, or only where the support is not bit-identical? Then state the two final states whole (what the finish does with an approximating face of a finished operand; what a gather does; what a moved face does; what is stored and who reads it; which sentence changes, quoted) and say which you recommend and whether the other's reason is answered. If after that you still differ, say so plainly: it is then a split for Ev, and I need each side's cost of being wrong in one line.
- On 2: given the fact above, one answer each, and whether the other's reason is answered.
- Check each factual sentence you sign against the tree; mark what you could not.
- Do not move to the other's position because it is the other's. Say what argument moved you, or that none did.
