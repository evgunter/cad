## For Ev

**The state gains one clause, and I would not land the text without it.** Your one question stands as asked; this is the addition. Terms as before: a *dual* is a number carrying derivatives; its *base* is the value alone; a *door* is one step of the build (a Boolean, a blend); a *finding* is a check that can refuse the build.

- A plain build makes some findings in the middle of a door, not when the body is finished. The clearest is accepting a number that a search proposed, such as where a curve crosses a surface: the door checks the number really lies on the surface before storing it.
- Today a derivative run skips those checks because a separate plain build made them. Our text removes that separate build and said every check moves to the finish. For these it cannot: by the finish, what the check needs is gone.
- **The clause:** in a build with derivatives, a check a plain build makes inside a door is made inside that same door, by the plain build's own checking code, on the plain values. No number carrying a derivative enters checking code. That is still by type.
- This rewords one sentence you approved on PR 7155 (certification is closed to a dual "on the dual's value as well as its tangent"). The reason it gave was that another build had already made the finding. With one build, the finding has to be made on the values once, by the base scalar's code.

## For the orchestrator

**1. Each door-time finding: where a base-scalar build makes it, whether its finish repeats it, and where the state as signed makes it.**

| Finding | Base build makes it at | Finish repeats? | In the signed text |
|---|---|---|---|
| An edge's certificate at attach | the door (`topo/src/props.rs`, `impl AtRestPolicy for f64`, `attach_edge` → `certifying_attach`) | yes: check 2 re-certifies (probe Q5; not re-read by me) | at the base finish. Covered. |
| Fitted pcurve certificates (`FittedLane`) | the door | yes, by the other designer's read of `topo/src/pcurves/tier3.rs` (`RowAtRest`); not re-read by me | at the base finish. Covered if that read is complete. |
| The census (`⊔`'s gate) | `AtRestPolicy::finish_assembled` (`props.rs`, the trait) | it *is* a finish | at the base finish. Covered: the dual policy's `finish_assembled_completed` runs none today (`props.rs`, the `Dual` impl), and the state replaces it. |
| Offset fit (`OffsetFitLane::recertify`), the shell door, a measure's quadrature | the door, through a lane | not that I know | refused at the dual door, as today (the dual's lanes are `None`; probe bound report §1). Covered, by refusal. |
| **Admission of a proposed number** (`geom_core::solved::decide_admit`; `curve_face::StoresCrossing`) | the door: "the value exists only after the check ran on it" (`geom-core/src/solved.rs`, module doc) | **no**: the candidate, its bracket and the residual are the door's, not the body's | **nowhere.** `geom-brep/src/curve_face/store.rs`, `impl<B: Decide> StoresCrossing for Dual<B>`: "No check runs, and no band is read". |
| Other certify halves a door runs through `Real::certified` | the door | **unknown, per site** | nowhere, where the half yields a finding the finish does not repeat (`dual.rs`, `fn certified` runs nothing). |

The probe's timer puts the door-time certifying outside the gate at 0.25 s of a 2.41 s corpus (its C). That is not small, and only part of it is edge attachment.

**2. So "Not a weakening" is false as signed, and the state has a hole.** A dual build would store a proposed crossing the base door would have refused. Later readers in that door would then act on it. The finish might or might not catch it (tier 3's residual check is a different criterion from the admit check's band), and in the meantime the readers run on a value no check admitted. That is the same class as PR 6735's "readers run on bodies tier 3 refused", with no record left to stop it.

**3. What the state is, repaired.** The principle, of which "copy out and gate at each finish" is one case:

> In a dual build every finding the base scalar's build makes is made once, by the base scalar's own code on base-scalar data, in the same build: at a finish, on the body copied out; at a door, on the value channel the door already holds.

- It is by type, as before. The certifying side takes base-typed data (`decide_admit<T: Certifies>`; `StoresCrossing` at a certifying scalar). A proposal is already "on the value channel" and "holds no `T`" (geom-brep README, the `curve_face::Place` paragraph). So the dual's side of the storing door can hand the same proposal to the base scalar's side, take the admitted value and its reach, and add the tangent. No dual-typed number crosses.
- What may wait for the finish is what the finish repeats (an edge's certificate). That is a criterion, not a list. Which findings meet it is a census for the probe, not something the text names.
- Lane doors that cannot give a derivative keep refusing at a dual. Unchanged.
- I considered the wider form (every certify half runs at its door on the value view, and the dual body carries base-typed certificates). I do not hold it. It reverses "no certificate is copied from the dual body", it needs a certificate type at the value scalar inside a dual body, and it is close to the form the other designer withdrew. The narrower principle closes the hole without it.

**4. What a dual door that solves a number reads for its reach.** The reach the base scalar's admit door states when it admits the value-channel candidate, in the same build (`solved.rs`, `Admitted<V, B>` with `B = Reach`). Today's `Bounded::Lifted` hands on "the searched door's statement" unchecked (`store.rs`, the `Dual` impl's doc).

**5. Sentences 1 to 3, and one more beside them.**
1. geom-core README, DL5.2: "at a dual it keeps the base value's bits and adds the tangent of the equation the root solves (…), and runs no check, since the base build made the finding (DL5.3)." → "at a dual the base scalar's admit door runs on the value channel, in the same build, and the dual side keeps the admitted value's bits and adds the tangent of the equation the root solves (…); the dual side makes no finding of its own (DL5.3)."
2. geom-brep README: "answers at every deciding scalar, a dual the meetings its base build finds." → "answers at every deciding scalar, a dual on its value channel."
3. geom-brep README: "at a dual the base build's reach is stated beside the lifted value." → "at a dual the reach the base scalar's admit door stated, on the value channel, is kept beside the lifted value."
4. geom-brep README, same paragraph, not in your list: "at a dual the base build's bits are kept and the tangent is the one the equation the root solves determines" → "at a dual the value the base scalar's side admitted is kept, bit for bit, and the tangent is the one the equation the root solves determines".

**6. Clauses of the signed text that change.**
- DL3: "Doors at a dual construct and never certify: nothing a dual instantiates is bounded on a certifying trait, and a dual's edge carries no certificate." → "No dual-typed number enters certifying code: nothing a dual instantiates is bounded on a certifying trait, and a dual's edge carries no certificate. A finding the base scalar's build makes at a door, and its finish does not repeat, is made at that door in a dual build too: by the base scalar's side of the door, on the value channel, once."
- DL3, "Not a weakening": add "and every finding a base-scalar build makes at a door is made in the same build, at that door or at the finish that repeats it."
- DL5.3, first bullet. "It is closed to a dual by type, on its interior as well as at its doors, and on the dual's value as well as its tangent: the finding is made on the base body each finish copies out (DL3), and never on the dual." → "It is closed to a dual by type, on its interior as well as at its doors: no dual-typed number enters it. In a dual build a finding is made by the base scalar's own code, on the base body a finish copies out or, at a door, on the value channel (DL3); the dual makes none."
- The failing-edge sentence, "No certificate is copied from the dual body", the pair, the request, and both DESIGN sentences stand.

**7. ERROR-DESIGN's open entry.** "**Vector-forward duals / reverse mode** — pure performance; revisit when the Band 4 corpus prices n-pass sensitivity runs." changes: several slots per number are adopted here, and not for performance. They are what lets one build carry every parameter, so the base is gated in the build that made the derivatives. → "**Reverse mode** — pure performance; revisit when a corpus prices sensitivity builds with many parameters. (Several derivative slots per number are DUAL-DESIGN DL3's.)" I read only the line you quoted, not the list around it.

**8. Not established, and it decides whether the repair is complete.**
- A census of every `Real::certified` call site and every `decide_admit` / `StoresCrossing` site: what each yields (a certificate the body holds, or a finding alone) and whether tier 3 repeats it. Until then the fourth and sixth rows of the table are "unknown per site".
- That the base scalar's side of each such door can be called from the dual's side with what the door holds on the value channel. True of proposals by the README's own words. Not shown for a certify half whose inputs are `T`-typed geometry: it would need the value view of those inputs, which exists for five families today (`Real::view`, per the probe).
- That tier 3's check 2 and the pcurve pass repeat everything the door-time edge and row certification finds. Both are others' reads.
